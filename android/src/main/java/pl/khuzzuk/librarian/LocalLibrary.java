package pl.khuzzuk.librarian;

import org.json.JSONObject;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.security.*;
import java.util.Locale;

final class LocalLibrary {
    private final File root;
    LocalLibrary(File root) { this.root = root; }

    LibraryIndex loadIndex() throws Exception {
        File file = new File(root, "bibliografia.json");
        if (!file.isFile()) return null;
        JSONObject data = new JSONObject(new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8));
        if (data.getInt("version") != 1) return null;
        return new LibraryIndex(data);
    }

    void saveIndex(JSONObject catalog) throws IOException {
        File tmp = File.createTempFile("bibliografia-", ".part", root);
        try {
            Files.write(tmp.toPath(), catalog.toString().getBytes(StandardCharsets.UTF_8));
            publish(tmp, new File(root, "bibliografia.json"));
        } finally { tmp.delete(); }
    }

    private static void publish(File tmp, File destination) throws IOException {
        Files.move(tmp.toPath(), destination.toPath(), StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING);
    }

    static boolean isPdf(String path) {
        return path.toLowerCase(Locale.ROOT).endsWith(".pdf");
    }

    private File destination(String path, String hash) {
        if (isPdf(path)) return new File(root, hash + ".pdf");
        String name = new File(path).getName().toLowerCase(Locale.ROOT);
        int dot = name.lastIndexOf('.');
        String suffix = dot < 0 ? "" : name.substring(dot);
        return new File(new File(root, "attachments"), hash + (suffix.matches("[.][a-z0-9]{1,16}") ? suffix : ".bin"));
    }

    File cached(String path, String hash) {
        if (hash == null || !hash.matches("(?i)[a-f0-9]{64}")) return null;
        File file = destination(path, hash.toLowerCase(Locale.ROOT));
        return file.isFile() ? file : null;
    }

    interface Download { void write(OutputStream stream) throws Exception; }

    File obtain(String path, String expected, Download download) throws Exception {
        File existing = cached(path, expected);
        if (existing != null) return existing;
        File tmp = File.createTempFile("pobieranie-", ".part", root);
        try {
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            try (OutputStream out = new DigestOutputStream(new FileOutputStream(tmp), digest)) {
                download.write(out);
            }
            StringBuilder hex = new StringBuilder(64);
            for (byte b : digest.digest()) hex.append(String.format(Locale.ROOT, "%02x", b & 255));
            String hash = hex.toString();
            if (expected != null && !expected.isEmpty() && !hash.equalsIgnoreCase(expected))
                throw new IOException("Plik na Dysku ma inną sumę niż w bibliografii. Zsynchronizuj materiały na komputerze i odśwież bibliotekę.");
            if (isPdf(path)) try (PageAdapter check = new PageAdapter(tmp)) {
                if (check.getCount() == 0) throw new IOException("PDF nie zawiera stron.");
            }
            File destination = destination(path, hash);
            File directory = destination.getParentFile();
            if (!directory.isDirectory() && !directory.mkdirs() && !directory.isDirectory())
                throw new IOException("Nie można utworzyć katalogu załączników.");
            publish(tmp, destination);
            return destination;
        } finally { tmp.delete(); }
    }
}
