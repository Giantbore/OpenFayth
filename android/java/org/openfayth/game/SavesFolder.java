package org.openfayth.game;

import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.UriPermission;
import android.database.Cursor;
import android.net.Uri;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.RandomAccessFile;
import java.nio.channels.FileLock;
import java.nio.charset.StandardCharsets;
import java.text.SimpleDateFormat;
import java.util.Arrays;
import java.util.Date;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeSet;

/**
 * The folder of the phone chosen for the saves. The game only reads and writes real files, so memcard0 stays where
 * it is and is synchronised with that folder. Nothing is ever deleted there.
 */
final class SavesFolder {
    private static final String TREE = "savesTree", NAME = "savesTreeName";
    private static final String MANIFEST = "saves-folder.txt", LOCK = "saves-folder.lock";
    private static final String REPLACED = "saves-replaced";
    private static final int FILE_LIMIT = 8 << 20;
    private static final long LOCK_WAIT_MS = 5000;

    static final int NOTHING = 0, RECORD = 1, EXPORT = 2, IMPORT = 3;

    /** Guards {@link #gameStarts} while a file is put in memcard0. */
    private static final Object GATE = new Object();
    private static volatile int gameStarts;

    static final class Result {
        /** Saves with at least one file copied, either way. */
        final int saves;
        /** Null when all went well. */
        final String error;
        /** The other process was synchronising: nothing was done. */
        final boolean busy;

        private Result(int saves, String error, boolean busy) {
            this.saves = saves;
            this.error = error;
            this.busy = busy;
        }
    }

    // ---- The choice ----

    private static SharedPreferences settings(Context context) {
        return context.getSharedPreferences("settings", Context.MODE_PRIVATE);
    }

    static boolean chosen(Context context) {
        return settings(context).getString(TREE, null) != null;
    }

    static String name(Context context) {
        return settings(context).getString(NAME, "chosen folder");
    }

    static void choose(Context context, Uri tree) throws SecurityException {
        int flags = Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
        ContentResolver resolver = context.getContentResolver();
        resolver.takePersistableUriPermission(tree, flags);
        String old = settings(context).getString(TREE, null);
        if (old != null && !old.equals(tree.toString())) release(resolver, Uri.parse(old));
        String name = null;
        try {
            Entry root = root(resolver, tree);
            name = root == null ? null : root.name;
        } catch (IOException | RuntimeException e) {
            android.util.Log.w("OpenFayth", "name of the save folder", e);
        }
        settings(context).edit().putString(TREE, tree.toString())
                .putString(NAME, name != null ? name : "chosen folder").apply();
    }

    static void forget(Context context) {
        String old = settings(context).getString(TREE, null);
        if (old != null) release(context.getContentResolver(), Uri.parse(old));
        settings(context).edit().remove(TREE).remove(NAME).apply();
    }

    private static void release(ContentResolver resolver, Uri tree) {
        try {
            resolver.releasePersistableUriPermission(tree,
                    Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
        } catch (SecurityException e) {
            // Already gone.
        }
    }

    /** To call before the game starts: no sync asked until now writes into memcard0 any more. */
    static void stopPulling() {
        synchronized (GATE) {
            gameStarts++;
        }
    }

    // ---- The decision ----

    /**
     * What to do with one file. {@code known}: it is in the manifest; {@code writing}: a copy to the folder was cut,
     * so the document cannot be trusted; {@code same}: both contents are identical.
     */
    static int decide(boolean local, boolean document, boolean known, boolean writing, boolean localChanged,
            boolean documentChanged, boolean same, boolean localNewer, boolean pull) {
        if (local && !document) return EXPORT;
        if (!local) {
            if (!document || writing || known && !documentChanged) return NOTHING;
            return pull ? IMPORT : NOTHING;
        }
        if (writing) return same ? RECORD : EXPORT;
        if (known && !localChanged && !documentChanged) return NOTHING;
        if (known && !documentChanged) return EXPORT;
        if (same) return RECORD;
        if (known && !localChanged) return pull ? IMPORT : NOTHING;
        if (localNewer) return EXPORT;
        return pull ? IMPORT : NOTHING;
    }

    // ---- Synchronisation ----

    /** Works in either process. With {@code pull}, the folder may also change memcard0: never while the game runs. */
    static Result sync(Context context, boolean pull) {
        int starts = gameStarts;   // read before waiting for another sync
        return locked(context, pull, starts);
    }

    private static synchronized Result locked(Context context, boolean pull, int starts) {
        try {
            String tree = settings(context).getString(TREE, null);
            if (tree == null) return new Result(0, null, false);
            File files = Storage.folder(context);
            if (files == null) return new Result(0, "SD card not available", false);
            try (RandomAccessFile lockFile = new RandomAccessFile(new File(files, LOCK), "rw")) {
                long end = System.currentTimeMillis() + LOCK_WAIT_MS;
                FileLock lock;
                while ((lock = lockFile.getChannel().tryLock()) == null) {
                    if (System.currentTimeMillis() > end) return new Result(0, "saves are being copied", true);
                    Thread.sleep(100);
                }
                try {
                    return new Run(context, files, Uri.parse(tree), pull, starts).all();
                } finally {
                    lock.release();
                }
            }
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return new Result(0, "interrupted", true);
        } catch (IOException | RuntimeException e) {
            android.util.Log.w("OpenFayth", "save folder", e);
            return new Result(0, "folder not available", false);
        }
    }

    /** A file or folder of the chosen tree. */
    private static final class Entry {
        String id, name;
        boolean folder;
        long size, modified;
    }

    /** One line of the manifest: both sides as they were at the last sync. */
    private static final class Record {
        long localSize, localTime, size, time;
        boolean writing;
    }

    private static final String[] COLUMNS = {Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME,
            Document.COLUMN_MIME_TYPE, Document.COLUMN_SIZE, Document.COLUMN_LAST_MODIFIED};

    private static Entry entry(Cursor c) {
        Entry e = new Entry();
        e.id = c.getString(0);
        e.name = c.getString(1);
        e.folder = Document.MIME_TYPE_DIR.equals(c.getString(2));
        e.size = c.isNull(3) ? -1 : c.getLong(3);
        e.modified = c.isNull(4) ? 0 : c.getLong(4);
        return e;
    }

    private static Entry query(ContentResolver resolver, Uri document) throws IOException {
        try (Cursor c = resolver.query(document, COLUMNS, null, null, null)) {
            if (c == null || !c.moveToFirst()) return null;
            return entry(c);
        }
    }

    private static Entry root(ContentResolver resolver, Uri tree) throws IOException {
        return query(resolver, DocumentsContract.buildDocumentUriUsingTree(tree,
                DocumentsContract.getTreeDocumentId(tree)));
    }

    private static boolean usable(String name) {
        return name != null && !name.isEmpty() && !name.equals(".") && !name.contains("..") && name.indexOf('/') < 0
                && name.indexOf('\t') < 0 && name.indexOf('\n') < 0
                && !name.endsWith(".new") && !name.endsWith(".part") && !name.endsWith(".tmp");
    }

    /** A folder only found in the chosen one is taken if it is named like a PS2 save (BESCES-50491...). */
    private static boolean saveName(String name) {
        return name.matches("B[A-Z]{5}-[0-9]{5}.*");
    }

    private static final class Run {
        private final ContentResolver resolver;
        private final Uri tree;
        private final boolean pull;
        private final int starts;
        private final File files, card, manifest;
        private final Map<String, Record> records = new LinkedHashMap<>();
        private final Map<String, File> locals = new LinkedHashMap<>();
        private final Map<String, Entry> documents = new LinkedHashMap<>();
        private final Map<String, String> folders = new LinkedHashMap<>();
        private final Set<String> copied = new HashSet<>();
        private final String stamp = new SimpleDateFormat("yyyyMMdd-HHmmss", Locale.US).format(new Date());

        Run(Context context, File files, Uri tree, boolean pull, int starts) {
            this.resolver = context.getContentResolver();
            this.files = files;
            this.card = new File(files, "memcard0");
            this.manifest = new File(files, MANIFEST);
            this.tree = tree;
            this.pull = pull;
            this.starts = starts;
        }

        Result all() throws IOException {
            if (!permitted()) return new Result(0, "folder not available", false);
            Entry root = root(resolver, tree);
            if (root == null || !root.folder) return new Result(0, "folder not available", false);
            readManifest();
            listCard();
            listTree(root.id);
            Set<String> paths = new TreeSet<>(locals.keySet());
            paths.addAll(documents.keySet());
            records.keySet().retainAll(paths);
            String error = null;
            for (String path : paths) {
                try {
                    one(path, root.id);
                } catch (IOException | RuntimeException e) {
                    android.util.Log.w("OpenFayth", "save folder: " + path, e);
                    error = "some saves could not be copied";
                }
            }
            writeManifest();
            return new Result(copied.size(), error, false);
        }

        private boolean permitted() {
            for (UriPermission p : resolver.getPersistedUriPermissions()) {
                if (p.getUri().equals(tree) && p.isReadPermission() && p.isWritePermission()) return true;
            }
            return false;
        }

        private void listCard() throws IOException {
            if (!card.exists()) return;
            File[] saves = card.listFiles();
            if (saves == null) throw new IOException("Cannot read memcard0.");
            for (File save : saves) {
                if (!save.isDirectory() || !usable(save.getName())) continue;
                File[] inside = save.listFiles();
                if (inside == null) throw new IOException("Cannot read " + save);
                for (File f : inside) {
                    if (f.isFile() && usable(f.getName())) locals.put(save.getName() + "/" + f.getName(), f);
                }
            }
        }

        /** A listing that fails stops the sync: taking it for empty would make duplicates. */
        private Map<String, Entry> children(String id) throws IOException {
            Map<String, Entry> found = new LinkedHashMap<>();
            try (Cursor c = resolver.query(DocumentsContract.buildChildDocumentsUriUsingTree(tree, id), COLUMNS,
                    null, null, null)) {
                if (c == null) throw new IOException("Cannot list the folder.");
                while (c.moveToNext()) {
                    Entry e = entry(c);
                    if (usable(e.name)) found.put(e.name, e);
                }
            }
            return found;
        }

        private void listTree(String rootId) throws IOException {
            for (Entry save : children(rootId).values()) {
                if (!save.folder) continue;
                if (!saveName(save.name) && !new File(card, save.name).isDirectory()) continue;
                folders.put(save.name, save.id);
                for (Entry f : children(save.id).values()) {
                    if (!f.folder) documents.put(save.name + "/" + f.name, f);
                }
            }
        }

        private void one(String path, String rootId) throws IOException {
            File local = locals.get(path);
            Entry document = documents.get(path);
            Record record = records.get(path);
            if (local == null) local = new File(card, path);
            boolean here = local.isFile();
            long localSize = here ? local.length() : 0, localTime = here ? local.lastModified() : 0;
            if (localSize > FILE_LIMIT || document != null && document.size > FILE_LIMIT) return;
            boolean known = record != null;
            boolean writing = known && record.writing;
            boolean localChanged = !known || localSize != record.localSize || localTime != record.localTime;
            boolean documentChanged = !known || document != null
                    && (document.size != record.size || document.modified != record.time);
            byte[] mine = null, theirs = null;
            if (here && document != null && (documentChanged || writing)) {
                mine = read(new FileInputStream(local));
                theirs = read(open(document));
            }
            boolean same = mine != null && Arrays.equals(mine, theirs);
            boolean newer = document != null && localTime >= document.modified;

            switch (decide(here, document != null, known, writing, localChanged, documentChanged, same, newer, pull)) {
                case RECORD:
                    record(path, localSize, localTime, document);
                    break;
                case EXPORT:
                    if (mine == null) mine = read(new FileInputStream(local));
                    if (document != null && (documentChanged || writing)) {
                        if (theirs == null) theirs = read(open(document));
                        if (!Arrays.equals(mine, theirs)) keep(path, theirs);
                    }
                    export(path, rootId, document, mine, localSize, localTime);
                    break;
                case IMPORT:
                    if (theirs == null) theirs = read(open(document));
                    pullIn(path, local, document, theirs);
                    break;
                default:
            }
        }

        private void record(String path, long localSize, long localTime, Entry document) {
            Record r = new Record();
            r.localSize = localSize;
            r.localTime = localTime;
            r.size = document.size;
            r.time = document.modified;
            records.put(path, r);
        }

        private void export(String path, String rootId, Entry document, byte[] data, long localSize, long localTime)
                throws IOException {
            // Noted first: a document left half written must never come back into memcard0.
            Record mark = new Record();
            mark.writing = true;
            records.put(path, mark);
            writeManifest();
            int slash = path.indexOf('/');
            String id;
            if (document != null) {
                id = document.id;
            } else {
                String save = path.substring(0, slash);
                String folder = folders.get(save);
                if (folder == null) {
                    folder = create(rootId, Document.MIME_TYPE_DIR, save);
                    folders.put(save, folder);
                }
                id = create(folder, "application/octet-stream", path.substring(slash + 1));
            }
            Uri uri = DocumentsContract.buildDocumentUriUsingTree(tree, id);
            try (OutputStream out = resolver.openOutputStream(uri, "wt")) {
                if (out == null) throw new IOException("Cannot write " + path);
                out.write(data);
            }
            InputStream back = resolver.openInputStream(uri);
            if (back == null || !Arrays.equals(read(back), data)) throw new IOException("Incomplete copy: " + path);
            Entry written = query(resolver, uri);
            if (written == null) throw new IOException("Cannot find the copy of " + path);
            record(path, localSize, localTime, written);
            copied.add(path.substring(0, slash));
        }

        /** Makes a document of exactly this name, and returns its id. */
        private String create(String parent, String mime, String name) throws IOException {
            Uri made = DocumentsContract.createDocument(resolver,
                    DocumentsContract.buildDocumentUriUsingTree(tree, parent), mime, name);
            if (made == null) throw new IOException("Cannot create " + name);
            Entry e = query(resolver, made);
            if (e != null && !name.equals(e.name)) {
                try {
                    Uri renamed = DocumentsContract.renameDocument(resolver, made, name);
                    if (renamed != null) made = renamed;
                } catch (IOException | RuntimeException refused) {
                    android.util.Log.w("OpenFayth", "rename to " + name, refused);
                }
                e = query(resolver, made);
            }
            if (e == null || !name.equals(e.name)) {
                // Only the document just made here.
                DocumentsContract.deleteDocument(resolver, made);
                throw new IOException("The folder changes the name of " + name);
            }
            return e.id;
        }

        private void pullIn(String path, File local, Entry document, byte[] data) throws IOException {
            if (gameStarts != starts) return;
            if (document.size >= 0 && data.length != document.size) throw new IOException("Incomplete copy: " + path);
            if (local.isFile()) keep(path, read(new FileInputStream(local)));
            File part = new File(local.getPath() + ".part");
            // Held while memcard0 changes: a start of the game waits for this one small file, or forbids it.
            synchronized (GATE) {
                if (gameStarts != starts) return;
                try {
                    write(part, data);
                    if (!part.renameTo(local)) throw new IOException("Cannot rename " + part);
                } finally {
                    part.delete();
                }
            }
            record(path, local.length(), local.lastModified(), document);
            copied.add(path.substring(0, path.indexOf('/')));
        }

        /** Keeps a version about to be replaced. */
        private void keep(String path, byte[] data) throws IOException {
            File target = new File(files, REPLACED + "/" + stamp + "/" + path);
            for (int n = 2; target.exists(); n++) target = new File(files, REPLACED + "/" + stamp + "-" + n + "/" + path);
            write(target, data);
        }

        private InputStream open(Entry document) throws IOException {
            InputStream in = resolver.openInputStream(DocumentsContract.buildDocumentUriUsingTree(tree, document.id));
            if (in == null) throw new IOException("Cannot read " + document.name);
            return in;
        }

        private void readManifest() {
            if (!manifest.isFile()) return;
            try {
                String[] lines = new String(read(new FileInputStream(manifest)), StandardCharsets.UTF_8).split("\n");
                if (!lines[0].equals(tree.toString())) return;
                for (int i = 1; i < lines.length; i++) {
                    String[] v = lines[i].split("\t");
                    if (v.length != 6) continue;
                    Record r = new Record();
                    r.localSize = Long.parseLong(v[1]);
                    r.localTime = Long.parseLong(v[2]);
                    r.size = Long.parseLong(v[3]);
                    r.time = Long.parseLong(v[4]);
                    r.writing = v[5].equals("1");
                    records.put(v[0], r);
                }
            } catch (IOException | NumberFormatException e) {
                records.clear();
            }
        }

        private void writeManifest() throws IOException {
            StringBuilder text = new StringBuilder(tree.toString()).append('\n');
            for (Map.Entry<String, Record> e : records.entrySet()) {
                Record r = e.getValue();
                text.append(e.getKey()).append('\t').append(r.localSize).append('\t').append(r.localTime).append('\t')
                        .append(r.size).append('\t').append(r.time).append('\t').append(r.writing ? 1 : 0).append('\n');
            }
            File part = new File(manifest.getPath() + ".part");
            write(part, text.toString().getBytes(StandardCharsets.UTF_8));
            if (!part.renameTo(manifest)) throw new IOException("Cannot write " + manifest);
        }
    }

    /** Reads and closes. */
    private static byte[] read(InputStream in) throws IOException {
        try (InputStream source = in) {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] buffer = new byte[1 << 16];
            int n;
            while ((n = source.read(buffer)) > 0) {
                out.write(buffer, 0, n);
                if (out.size() > FILE_LIMIT) throw new IOException("File too large.");
            }
            return out.toByteArray();
        }
    }

    private static void write(File target, byte[] data) throws IOException {
        target.getParentFile().mkdirs();
        try (FileOutputStream out = new FileOutputStream(target)) {
            out.write(data);
            out.getFD().sync();
        }
    }
}
