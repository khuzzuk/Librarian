package pl.khuzzuk.librarian;

import android.net.Uri;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.*;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;

class DriveLibrary {
    private static final String FILES = "https://www.googleapis.com/drive/v3/files";
    private static final String FOLDER = "application/vnd.google-apps.folder";
    private final String token;

    DriveLibrary(String token) { this.token = token; }

    interface Progress {
        void update(long received, long total);
    }

    void download(String url, OutputStream output, Progress progress) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(url).openConnection();
        try {
            conn.setInstanceFollowRedirects(false);
            conn.setConnectTimeout(20000);
            conn.setReadTimeout(60000);
            conn.setRequestProperty("Authorization", "Bearer " + token);
            if (progress != null) conn.setRequestProperty("Accept-Encoding", "identity");
            int status = conn.getResponseCode();
            if (status != 200) throw new IOException("Dysk Google zwrócił HTTP " + status);
            try (InputStream input = conn.getInputStream()) {
                transfer(input, output, conn.getContentLengthLong(), progress);
            }
        } finally { conn.disconnect(); }
    }

    static void transfer(InputStream input, OutputStream output, long total, Progress progress) throws IOException {
        byte[] buffer = new byte[65536];
        long received = 0;
        long lastUpdate = 0;
        if (progress != null) progress.update(0, total);
        int n;
        while ((n = input.read(buffer)) != -1) {
            output.write(buffer, 0, n);
            received += n;
            long now = android.os.SystemClock.elapsedRealtime();
            if (progress != null && now - lastUpdate >= 100 && received != total) {
                progress.update(received, total);
                lastUpdate = now;
            }
        }
        if (progress != null) {
            if (total >= 0 && received != total) throw new EOFException("Pobrano niepełny plik. Spróbuj ponownie.");
            progress.update(received, total);
        }
    }

    private JSONObject json(String url) throws Exception {
        ByteArrayOutputStream data = new ByteArrayOutputStream();
        download(url, data, null);
        return new JSONObject(data.toString(StandardCharsets.UTF_8.name()));
    }

    private static String quote(String value) {
        return "'" + value.replace("\\", "\\\\").replace("'", "\\'") + "'";
    }

    private JSONObject child(String parent, String name, boolean folder) throws Exception {
        String q = quote(parent) + " in parents and trashed = false and name = " + quote(name);
        Uri.Builder base = Uri.parse(FILES).buildUpon().appendQueryParameter("q", q)
            .appendQueryParameter("fields", "nextPageToken,files(id,mimeType,sha256Checksum)");
        String token = "";
        JSONObject found = null;
        do {
            Uri.Builder page = base.build().buildUpon();
            if (!token.isEmpty()) page.appendQueryParameter("pageToken", token);
            JSONObject result = json(page.toString());
            JSONArray files = result.getJSONArray("files");
            for (int i = 0; i < files.length(); i++) {
                JSONObject file = files.getJSONObject(i);
                if (found != null || folder != FOLDER.equals(file.getString("mimeType")))
                    throw new IOException("Konflikt plików na Dysku Google: " + name);
                found = file;
            }
            token = result.optString("nextPageToken");
        } while (!token.isEmpty());
        if (found == null) throw new IOException("Nie znaleziono " + name + ". Sprawdź konto i wykonaj synchronizację w Librarian na komputerze.");
        return found;
    }

    private static String media(String id) { return FILES + "/" + Uri.encode(id) + "?alt=media"; }

    LibraryIndex publications(LocalLibrary local) throws Exception {
        String folder = child("root", "Librarian", true).getString("id");
        JSONObject catalog = json(media(child(folder, "bibliografia.json", false).getString("id")));
        if (catalog.getInt("version") != 1) throw new IOException("Nieobsługiwana wersja bibliografii.");
        LibraryIndex index = new LibraryIndex(catalog);
        local.saveIndex(catalog);
        return index;
    }

    File attachment(String path, String expected, LocalLibrary local, Progress progress) throws Exception {
        File cached = local.cached(path, expected);
        if (cached != null) return cached;
        String parent = child(child("root", "Librarian", true).getString("id"), "Katalog", true).getString("id");
        String[] parts = path.split("/", -1);
        for (int i = 0; i < parts.length; i++) {
            if (parts[i].isEmpty() || parts[i].equals("..") || parts[i].equals("."))
                throw new IOException("Niepoprawna ścieżka pliku.");
            JSONObject item = child(parent, parts[i], i + 1 < parts.length);
            parent = item.getString("id");
            if (i + 1 == parts.length && (expected == null || expected.isEmpty())) expected = item.optString("sha256Checksum");
        }
        String url = media(parent);
        return local.obtain(path, expected, out -> download(url, out, progress));
    }
}
