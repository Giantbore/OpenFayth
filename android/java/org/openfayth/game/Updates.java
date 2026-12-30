package org.openfayth.game;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;

import java.net.HttpURLConnection;
import java.net.URL;
import java.util.function.Consumer;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Reads the number of the latest release on GitHub. Nothing is sent or installed; silent without internet. See Engine for the update. */
final class Updates {
    private static final String PAGE = "https://github.com/mugigi/OpenFayth/releases/latest";
    private static final Pattern VERSION = Pattern.compile("(\\d{1,4})\\.(\\d{1,4})\\.(\\d{1,4})$");

    private Updates() {}

    /** Calls {@code show} on the main thread if there is a newer version. */
    static void ask(Activity activity, Consumer<String> show) {
        new Thread(() -> {
            try {
                HttpURLConnection page = (HttpURLConnection) new URL(PAGE).openConnection();
                page.setInstanceFollowRedirects(false);
                page.setRequestMethod("HEAD");
                page.setConnectTimeout(8000);
                page.setReadTimeout(8000);
                String address = page.getHeaderField("Location");
                page.disconnect();
                String current = Engine.version(activity);
                if (address == null || number(address) <= number(current)) return;
                String version = address.substring(address.lastIndexOf('v') + 1);
                activity.runOnUiThread(() -> {
                    if (!activity.isDestroyed()) show.accept(version);
                });
            } catch (Exception e) {
                // No internet: the game does not need it.
            }
        }).start();
    }

    static void open(Activity activity) {
        try {
            activity.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(PAGE)));
        } catch (android.content.ActivityNotFoundException e) {
            // No browser on this device.
        }
    }

    /** "…1.2.10" as one number that can be compared; -1 if there is none. */
    static long number(String text) {
        Matcher m = VERSION.matcher(text);
        if (!m.find()) return -1;
        return Long.parseLong(m.group(1)) * 100_000_000 + Long.parseLong(m.group(2)) * 10_000 + Long.parseLong(m.group(3));
    }
}
