package pl.khuzzuk.librarian;

import org.json.*;
import java.text.Collator;
import java.text.Normalizer;
import java.util.*;
import java.util.regex.Pattern;

final class LibraryIndex {
    static final List<String> DEFAULT_FIELDS = Collections.unmodifiableList(Arrays.asList("title","authors","year","kind","pdf"));
    final Map<String,String> fieldLabels = new LinkedHashMap<>();
    enum Order {
        TITLE("Tytuł A–Z"), YEAR("Rok wydania ↓"), ADDED("Ostatnio dodane");
        final String label;
        Order(String label) { this.label = label; }
        public String toString() { return label; }
    }

    private static final Pattern MARKS = Pattern.compile("\\p{M}+");
    private static String fold(String value) {
        String lower = value.toLowerCase(Locale.ROOT).replace('ł', 'l');
        return MARKS.matcher(Normalizer.normalize(lower, Normalizer.Form.NFD)).replaceAll("");
    }

    static final class Entry {
        final JSONObject record;
        final String title, authors, year, kind, added, searchable;
        final boolean hasPdf;
        final Map<String,String> extraFields = new LinkedHashMap<>();
        final Set<String> collections = new HashSet<>();

        Entry(JSONObject record, Map<String, String> parents) throws JSONException {
            this.record = record;
            title = record.getString("title");
            year = record.optString("year");
            kind = record.optString("kind");
            added = record.optString("added");
            JSONArray pdfs = record.optJSONArray("pdfs");
            hasPdf = pdfs != null && pdfs.length() > 0;
            List<String> names = new ArrayList<>();
            StringBuilder words = new StringBuilder(title).append(' ').append(year).append(' ').append(kind);
            JSONObject zotero = record.optJSONObject("zotero");
            JSONObject data = zotero == null ? null : zotero.optJSONObject("data");
            if (data != null) {
                for (String key : new String[]{"abstractNote","DOI","ISBN","publicationTitle","bookTitle"})
                    words.append(' ').append(data.optString(key));
                JSONArray tags = data.optJSONArray("tags");
                for (int i = 0; tags != null && i < tags.length(); i++) {
                    JSONObject tag = tags.optJSONObject(i);
                    if (tag != null) words.append(' ').append(tag.optString("tag"));
                }
                JSONArray creators = data.optJSONArray("creators");
                for (int i = 0; creators != null && i < creators.length(); i++) {
                    JSONObject c = creators.optJSONObject(i);
                    if (c == null) continue;
                    String name = c.optString("name").trim();
                    if (name.isEmpty()) name = (c.optString("firstName") + " " + c.optString("lastName")).trim();
                    words.append(' ').append(name);
                    if (!name.isEmpty() && "author".equals(c.optString("creatorType"))) names.add(name);
                }
            }
            JSONArray fields = record.optJSONArray("fields");
            List<String> fallback = new ArrayList<>();
            for (int i = 0; fields != null && i < fields.length(); i++) {
                JSONArray pair = fields.optJSONArray(i);
                if (pair == null) continue;
                String value = pair.optString(1);
                words.append(' ').append(value);
                String label = pair.optString(0).trim();
                if (!label.isEmpty() && !value.isEmpty()) {
                    if (Arrays.asList("autor","autorka","autorzy").contains(fold(label))) fallback.add(value);
                    else extraFields.merge(label, value, (a,b) -> a + ", " + b);
                }
            }
            if (data != null) {
                String[][] common = {{"DOI","DOI"},{"ISBN","ISBN"},{"abstractNote","Abstrakt"},{"publisher","Wydawca"},{"publicationTitle","Czasopismo"}};
                for (String[] field : common) {
                    String value = data.optString(field[0], "");
                    if (!value.isEmpty()) extraFields.putIfAbsent(field[1], value);
                }
            }
            authors = String.join(", ", names.isEmpty() ? fallback : names);
            searchable = fold(words.toString());
            JSONArray groups = record.optJSONArray("collections");
            for (int i = 0; groups != null && i < groups.length(); i++) {
                String id = groups.optString(i);
                while (id != null && !id.isEmpty() && collections.add(id)) id = parents.get(id);
            }
        }
    }

    private final List<Entry> all = new ArrayList<>();
    final Map<String,String> folders = new LinkedHashMap<>();
    private final Collator alphabet = Collator.getInstance(new Locale("pl"));

    LibraryIndex(JSONObject catalog) throws JSONException {
        Map<String,String> parents = new HashMap<>(), names = new HashMap<>();
        JSONArray groups = catalog.optJSONArray("collections");
        for (int i = 0; groups != null && i < groups.length(); i++) {
            JSONObject g = groups.getJSONObject(i);
            String id = g.getString("id");
            names.put(id, g.getString("name"));
            if (!g.isNull("parent")) parents.put(id, g.getString("parent"));
        }
        Map<String,String> paths = new HashMap<>();
        for (String id : names.keySet()) {
            LinkedList<String> path = new LinkedList<>();
            Set<String> seen = new HashSet<>();
            for (String n = id; names.containsKey(n) && seen.add(n); n = parents.get(n)) path.addFirst(names.get(n));
            paths.put(id, String.join(" › ", path));
        }
        List<String> ids = new ArrayList<>(names.keySet());
        ids.sort(Comparator.comparing(paths::get, alphabet));
        for (String id : ids) folders.put(id, paths.get(id));
        JSONArray records = catalog.getJSONArray("publications");
        Set<String> additional = new TreeSet<>();
        for (int i = 0; i < records.length(); i++) {
            Entry entry = new Entry(records.getJSONObject(i), parents);
            all.add(entry);
            additional.addAll(entry.extraFields.keySet());
        }
        fieldLabels.put("title","Tytuł"); fieldLabels.put("authors","Autorzy");
        fieldLabels.put("year","Rok"); fieldLabels.put("kind","Typ publikacji");
        fieldLabels.put("pdf","Oznaczenie PDF"); fieldLabels.put("added","Data dodania");
        for (String label : additional) fieldLabels.put("field/" + label, label);
    }
    List<Entry> select(String query, String folder, boolean pdfOnly, Order order) {
        String[] terms = fold(query.trim()).split("\\s+");
        List<Entry> result = new ArrayList<>();
        for (Entry entry : all) {
            if ((pdfOnly && !entry.hasPdf) || (!folder.isEmpty() && !entry.collections.contains(folder))) continue;
            boolean match = true;
            for (String term : terms) if (!entry.searchable.contains(term)) { match = false; break; }
            if (match) result.add(entry);
        }
        Comparator<Entry> byTitle = Comparator.comparing(e -> e.title, alphabet);
        Comparator<Entry> sorting = byTitle;
        if (order == Order.YEAR) sorting = Comparator.comparing((Entry e) -> e.year).reversed().thenComparing(byTitle);
        if (order == Order.ADDED) sorting = Comparator.comparing((Entry e) -> e.added).reversed().thenComparing(byTitle);
        result.sort(sorting);
        return result;
    }
}
