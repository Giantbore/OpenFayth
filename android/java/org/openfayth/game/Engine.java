package org.openfayth.game;

import android.content.Context;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.function.IntConsumer;
import java.util.zip.GZIPInputStream;

/**
 * One-click update, on the player's yes only: the engine of a newer release is downloaded, checked, and kept in the app's
 * private folder, where it is loaded instead of the one of the APK. The game's code, made from the player's disc, stays in
 * the APK. An engine that does not start twice in a row is thrown away: the one of the APK is used again.
 */
final class Engine {
    /** Interface between the engine and the game's code: game_abi::ABI_VERSION (a test compares them). */
    static final int INTERFACE = 1;
    private static final String RELEASES = "https://github.com/mugigi/OpenFayth/releases/download/setup-v";
    private static final String LIBRARY = "libmain.so", INFO = "engine.txt";
    private static final int LARGEST = 256 << 20, ATTEMPTS = 2;

    /** The release cannot be used by this APK: it must be made again with OpenFayth Setup. */
    static final class Incompatible extends IOException {
        Incompatible() { super("needs OpenFayth Setup"); }
    }

    private Engine() {}

    private static File folder(Context context) {
        return context.getDir("engine", Context.MODE_PRIVATE);
    }

    private static String packaged(Context context) {
        try {
            return context.getPackageManager().getPackageInfo(context.getPackageName(), 0).versionName;
        } catch (android.content.pm.PackageManager.NameNotFoundException e) {
            return "0.0.0";
        }
    }

    /** Version of the downloaded engine, or null if the one of the APK is to be used. */
    private static String downloaded(Context context) {
        String version = read(new File(folder(context), "current"));
        if (version == null || Updates.number(version) <= Updates.number(packaged(context))) return null;
        return new File(new File(folder(context), version), LIBRARY).isFile() ? version : null;
    }

    static String version(Context context) {
        String version = downloaded(context);
        return version != null ? version : packaged(context);
    }

    /** The downloaded engine to load, or null. Counts the attempt until {@link #works}. */
    static File toLoad(Context context) {
        String version = downloaded(context);
        if (version == null) return null;
        File attempts = new File(folder(context), "attempts");
        String done = read(attempts);
        int n = done == null ? 0 : done.length();
        if (n >= ATTEMPTS) {
            forget(context);
            write(new File(folder(context), "failed"), version);
            return null;
        }
        // Without this note, an engine that crashes would crash for ever.
        if (!write(attempts, n == 0 ? "1" : "11")) return null;
        return new File(new File(folder(context), version), LIBRARY);
    }

    /** The game runs, or was closed by the player. */
    static void works(Context context) {
        new File(folder(context), "attempts").delete();
    }

    /** Back to the engine of the APK. */
    static void forget(Context context) {
        new File(folder(context), "current").delete();
        clean(context, null);
    }

    /** True once after an engine was thrown away. */
    static boolean failed(Context context) {
        return new File(folder(context), "failed").delete();
    }

    private static void clean(Context context, String keep) {
        File[] files = folder(context).listFiles();
        if (files == null) return;
        for (File f : files) {
            if (f.getName().equals(keep) || f.getName().equals("current") || f.getName().equals("failed")) continue;
            File[] inside = f.listFiles();
            if (inside != null) for (File g : inside) g.delete();
            f.delete();
        }
    }

    /** Downloads and installs; the game must be closed. Not on the main thread. */
    static void install(Context context, String version, IntConsumer percent) throws Exception {
        if (!version.matches("\\d{1,4}(\\.\\d{1,4}){2}")) throw new IOException("wrong version");
        String[] entry = null;
        String list;
        try {
            list = new String(fetch(version, "engines.txt", 1 << 16, 0, percent), StandardCharsets.UTF_8);
        } catch (java.io.FileNotFoundException e) {
            throw new Incompatible();
        }
        for (String line : list.split("\n")) {
            String[] fields = line.trim().split("\\s+");
            if (fields.length == 4 && fields[0].equals("android")) entry = fields;
        }
        if (entry == null || !entry[1].equals(Integer.toString(INTERFACE)) || !entry[3].matches("[0-9a-fA-F]{64}")) {
            throw new Incompatible();
        }
        int size = Integer.parseInt(entry[2]);
        if (size <= 0 || size > LARGEST) throw new IOException("wrong size");
        byte[] archive = fetch(version, "engine-android.tar.gz", size, size, percent);
        if (archive.length != size || !hash(archive).equalsIgnoreCase(entry[3])) throw new IOException("the file received is wrong");
        byte[][] files = untar(archive);
        String info = new String(files[1], StandardCharsets.UTF_8);
        if (!version.equals(value(info, "version")) || !Integer.toString(INTERFACE).equals(value(info, "interface"))
                || !hash(files[0]).equalsIgnoreCase(value(info, "sha256"))) {
            throw new IOException("the file received is wrong");
        }
        File home = new File(folder(context), version);
        clean(context, downloaded(context));
        home.mkdirs();
        File library = new File(home, LIBRARY), part = new File(home, "part");
        try (FileOutputStream out = new FileOutputStream(part)) {
            out.write(files[0]);
            out.getFD().sync();
        }
        part.setReadOnly();
        if (!part.renameTo(library) || !write(new File(folder(context), "current"), version)) throw new IOException("cannot write");
        clean(context, version);
    }

    private static byte[] fetch(String version, String file, int largest, int expected, IntConsumer percent) throws IOException {
        // HttpURLConnection follows the redirections of GitHub, and never from https to http.
        HttpURLConnection page = (HttpURLConnection) new URL(RELEASES + version + "/" + file).openConnection();
        page.setConnectTimeout(20000);
        page.setReadTimeout(30000);
        try (InputStream in = page.getInputStream()) {
            return all(in, largest, n -> {
                if (expected > 0) percent.accept((int) Math.min(99, n * 100L / expected));
            });
        } finally {
            page.disconnect();
        }
    }

    private static byte[] all(InputStream in, int largest, IntConsumer progress) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] piece = new byte[1 << 16];
        for (int n; (n = in.read(piece)) >= 0; ) {
            if (out.size() + n > largest) throw new IOException("too large");
            out.write(piece, 0, n);
            progress.accept(out.size());
        }
        return out.toByteArray();
    }

    /** The library and its description: plain files with exactly these names, once each, and nothing else. */
    static byte[][] untar(byte[] archive) throws IOException {
        byte[] tar;
        try (InputStream in = new GZIPInputStream(new java.io.ByteArrayInputStream(archive))) {
            tar = all(in, LARGEST, n -> {});
        }
        byte[][] found = new byte[2][];
        for (int at = 0; at + 512 <= tar.length && tar[at] != 0; ) {
            int end = at;
            while (end < at + 100 && tar[end] != 0) end++;
            String name = new String(tar, at, end - at, StandardCharsets.UTF_8);
            int slot = name.equals(LIBRARY) ? 0 : name.equals(INFO) ? 1 : -1;
            boolean plain = tar[at + 156] == 0 || tar[at + 156] == '0';
            long size;
            try {
                size = Long.parseLong(new String(tar, at + 124, 12, StandardCharsets.US_ASCII).replace('\0', ' ').trim(), 8);
            } catch (NumberFormatException e) {
                throw new IOException("the file received is wrong");
            }
            if (slot < 0 || !plain || found[slot] != null || size < 0 || size > tar.length - at - 512) {
                throw new IOException("the file received is wrong");
            }
            found[slot] = java.util.Arrays.copyOfRange(tar, at + 512, at + 512 + (int) size);
            at += 512 + (int) ((size + 511) / 512 * 512);
        }
        if (found[0] == null || found[1] == null) throw new IOException("the file received is wrong");
        return found;
    }

    private static String value(String info, String name) {
        for (String line : info.split("\n")) {
            if (line.startsWith(name + "=")) return line.substring(name.length() + 1).trim();
        }
        return "";
    }

    static String hash(byte[] data) {
        try {
            StringBuilder text = new StringBuilder();
            for (byte b : MessageDigest.getInstance("SHA-256").digest(data)) text.append(String.format("%02x", b));
            return text.toString();
        } catch (java.security.NoSuchAlgorithmException e) {
            throw new IllegalStateException(e);
        }
    }

    private static String read(File file) {
        try (FileInputStream in = new FileInputStream(file)) {
            return new String(all(in, 64, n -> {}), StandardCharsets.UTF_8).trim();
        } catch (IOException e) {
            return null;
        }
    }

    private static boolean write(File file, String text) {
        File part = new File(file.getPath() + ".part");
        try (FileOutputStream out = new FileOutputStream(part)) {
            out.write(text.getBytes(StandardCharsets.UTF_8));
            out.getFD().sync();
        } catch (IOException e) {
            return false;
        }
        return part.renameTo(file);
    }
}
