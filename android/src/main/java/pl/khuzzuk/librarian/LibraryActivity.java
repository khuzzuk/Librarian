package pl.khuzzuk.librarian;

import android.app.*;
import android.content.Intent;
import android.graphics.Color;
import android.graphics.Typeface;
import android.text.Editable;
import android.text.TextWatcher;
import android.os.Bundle;
import android.view.*;
import android.widget.*;
import com.google.android.gms.auth.api.identity.*;
import com.google.android.gms.common.api.Scope;
import com.google.android.gms.common.api.ApiException;
import com.google.android.gms.common.api.CommonStatusCodes;
import org.json.*;
import java.io.*;
import java.util.*;
import java.util.concurrent.*;

public final class LibraryActivity extends Activity {
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private LibraryIndex index;
    private List<LibraryIndex.Entry> visible = Collections.emptyList();
    private String query = "", folder = "";
    private Set<String> rowFields;
    private boolean pdfOnly;
    private LibraryIndex.Order order = LibraryIndex.Order.TITLE;
    private BaseAdapter adapter;
    private TextView count;
    private Button reset;
    private EditText search;
    private ListView collectionList;
    private ProgressBar pdfProgress;
    private ListView list;
    private LinearLayout layout;
    private TextView status;
    private Button refresh;
    private PageAdapter pages;
    private File openFile;
    private LocalLibrary local;
    private boolean restoringPosition;
    private boolean controlsHidden;
    private Button readerBack;
    private String pendingHash;
    private String pendingPdf;
    private boolean busy;
    private boolean connected;
    private boolean awaitingConsent;
    private int selected;
    private JSONObject downloadDetails;

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        local = new LocalLibrary(getFilesDir());
        connected = getPreferences(MODE_PRIVATE).getBoolean("driveConnected", false);
        folder = getPreferences(MODE_PRIVATE).getString("lastCollection", "");
        rowFields = new HashSet<>(getPreferences(MODE_PRIVATE).getStringSet("rowFields", new HashSet<>(LibraryIndex.DEFAULT_FIELDS)));
        if (state != null) {
            pendingPdf = state.getString("pendingPdf");
            pendingHash = state.getString("pendingHash");
            awaitingConsent = state.getBoolean("awaitingConsent");
            query = state.getString("query", "");
            folder = state.getString("folder", folder);
            pdfOnly = state.getBoolean("pdfOnly");
            order = LibraryIndex.Order.valueOf(state.getString("order", "TITLE"));
        }
        showLibrary();
        if (awaitingConsent) working(true, "Oczekiwanie na odpowiedź Google…");
        else if (connected) {
            working(true, "Otwieranie biblioteki…");
            worker.execute(() -> {
                LibraryIndex saved = null;
                try { saved = local.loadIndex(); } catch (Exception ignored) { /* Reload from Drive. */ }
                LibraryIndex cached = saved;
                runOnUiThread(() -> {
                    if (isDestroyed() || isFinishing()) return;
                    if (cached != null) showIndex(cached);
                    else { busy = false; authorize(null, false); }
                });
            });
        }
    }
    @Override protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        state.putString("pendingPdf", pendingPdf);
        state.putString("pendingHash", pendingHash);
        state.putBoolean("awaitingConsent", awaitingConsent);
        state.putString("query", query);
        state.putString("folder", folder);
        state.putBoolean("pdfOnly", pdfOnly);
        state.putString("order", order.name());
    }
    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }
    private TextView text(String value, int size) {
        TextView view = new TextView(this);
        view.setText(value);
        view.setTextSize(size);
        view.setTextColor(Color.rgb(28, 49, 48));
        return view;
    }
    private void screen() {
        pdfProgress = null;
        layout = new LinearLayout(this);
        layout.setOrientation(LinearLayout.VERTICAL);
        layout.setFitsSystemWindows(true);
        layout.setPadding(dp(12), dp(12), dp(12), 0);
        setContentView(layout);
    }
    private void showLibrary() {
        screen();
        layout.setFocusableInTouchMode(true);
        TextView heading = text("Biblioteka", 28);
        heading.setTypeface(Typeface.SERIF, Typeface.BOLD);
        heading.setTextColor(Color.rgb(0, 76, 82));
        refresh = new Button(this);
        refresh.setText(connected ? "Odśwież z Dysku Google" : "Połącz z Dyskiem Google");
        refresh.setOnClickListener(v -> authorize(null, true));
        if (index == null) {
            layout.addView(heading);
            layout.addView(refresh, -2, -2);
        } else {
            LinearLayout header = new LinearLayout(this);
            header.setGravity(Gravity.CENTER_VERTICAL);
            header.addView(heading, new LinearLayout.LayoutParams(0,-2,1));
            refresh.setText("Odśwież");
            refresh.setContentDescription("Odśwież z Dysku Google");
            header.addView(refresh, -2, -2);
            layout.addView(header);
        }
        status = text(connected ? "" : "Wybierz konto, na którym Librarian zapisuje bibliotekę.", 16);
        if (connected) status.setVisibility(View.GONE);
        layout.addView(status);
        if (index != null) buildControls();
        list = new ListView(this);
        layout.addView(list, -1, -1);
        adapter = new BaseAdapter() {
            public int getCount() { return visible.size(); }
            public LibraryIndex.Entry getItem(int i) { return visible.get(i); }
            public long getItemId(int i) { return i; }
            public View getView(int i, View reuse, ViewGroup parent) {
                LibraryIndex.Entry entry = getItem(i);
                LinearLayout row = (LinearLayout) reuse;
                if (row == null) {
                    row = new LinearLayout(LibraryActivity.this);
                    row.setOrientation(LinearLayout.HORIZONTAL);
                    row.setGravity(Gravity.CENTER_VERTICAL);
                    row.setPadding(dp(4), dp(10), dp(4), dp(10));
                    LinearLayout fields = new LinearLayout(LibraryActivity.this);
                    fields.setOrientation(LinearLayout.VERTICAL);
                    fields.setPadding(0, 0, dp(8), 0);
                    row.addView(fields, new LinearLayout.LayoutParams(0, -2, 1));
                    TextView title = text("", 18);
                    title.setTypeface(Typeface.SERIF, Typeface.BOLD);
                    fields.addView(title);
                    fields.addView(text("", 15));
                    TextView meta = text("", 13);
                    meta.setTextColor(Color.rgb(0, 85, 90));
                    fields.addView(meta);
                    fields.addView(text("", 14));
                    LinearLayout actions = new LinearLayout(LibraryActivity.this);
                    actions.setOrientation(LinearLayout.VERTICAL);
                    row.addView(actions, dp(48), -2);
                }
                LinearLayout fields = (LinearLayout) row.getChildAt(0);
                TextView title = (TextView) fields.getChildAt(0);
                title.setText(entry.title);
                title.setVisibility(rowFields.contains("title") ? View.VISIBLE : View.GONE);
                TextView authors = (TextView)fields.getChildAt(1);
                authors.setText(entry.authors);
                authors.setVisibility(rowFields.contains("authors") && !entry.authors.isEmpty() ? View.VISIBLE : View.GONE);
                List<String> meta = new ArrayList<>();
                if (rowFields.contains("year") && !entry.year.isEmpty()) meta.add(entry.year);
                if (rowFields.contains("kind") && !entry.kind.isEmpty()) meta.add(entry.kind);
                if (rowFields.contains("pdf") && entry.hasPdf) meta.add("PDF");
                if (rowFields.contains("added") && !entry.added.isEmpty()) meta.add("Dodano " + entry.added);
                TextView metadata = (TextView)fields.getChildAt(2);
                metadata.setText(String.join("  ·  ",meta));
                metadata.setVisibility(meta.isEmpty() ? View.GONE : View.VISIBLE);
                List<String> extra = new ArrayList<>();
                for (Map.Entry<String,String> field : entry.extraFields.entrySet()) {
                    if (rowFields.contains("field/" + field.getKey())) extra.add(field.getKey() + ": " + field.getValue());
                }
                if (title.getVisibility() == View.GONE && authors.getVisibility() == View.GONE && meta.isEmpty() && extra.isEmpty())
                    extra.add("Brak wartości w wybranych polach");
                TextView extraView = (TextView)fields.getChildAt(3);
                extraView.setText(String.join("\n",extra));
                extraView.setVisibility(extra.isEmpty() ? View.GONE : View.VISIBLE);
                LinearLayout actions = (LinearLayout) row.getChildAt(1);
                actions.removeAllViews();
                for (String path : paths(entry.record)) {
                    actions.addView(attachmentButton(entry.record, path, null), dp(48), dp(48));
                }
                return row;
            }
        };
        list.setAdapter(adapter);
        if (index != null) filter(false);
        list.setSelection(selected);
        list.setOnItemClickListener((parent, view, pos, id) -> {
            selected = pos;
            details(visible.get(pos).record);
        });
    }

    void showIndex(LibraryIndex fresh) {
        index = fresh;
        if (!folder.isEmpty() && !index.folders.containsKey(folder)) rememberCollection("");
        busy = false; selected = 0;
        showLibrary();
    }

    private void buildControls() {
        showCollections();
        LinearLayout bar = new LinearLayout(this);
        search = new EditText(this);
        search.setSingleLine(true);
        search.setTextSize(16);
        search.setHint("Szukaj w opisach");
        search.setText(query);
        bar.addView(search, new LinearLayout.LayoutParams(0,-2,1));
        Button options = new Button(this);
        options.setText("Widok");
        options.setOnClickListener(v -> chooseView());
        bar.addView(options,-2,-2);
        layout.addView(bar);
        LinearLayout summary = new LinearLayout(this);
        summary.setGravity(Gravity.CENTER_VERTICAL);
        count = text("",14);
        summary.addView(count,new LinearLayout.LayoutParams(0,-2,1));
        reset = new Button(this);
        reset.setText("Wyczyść");
        reset.setOnClickListener(v -> {
            rememberCollection("");
            collectionList.setItemChecked(0, true);
            collectionList.setSelection(0);
            pdfOnly = false; order = LibraryIndex.Order.TITLE;
            search.setText("");
            filter(true);
        });
        summary.addView(reset,-2,-2);
        layout.addView(summary);
        search.addTextChangedListener(new TextWatcher() {
            public void beforeTextChanged(CharSequence s,int start,int n,int after) {}
            public void onTextChanged(CharSequence s,int start,int before,int n) { query = s.toString(); filter(true); }
            public void afterTextChanged(Editable s) {}
        });
    }

    private void rememberCollection(String id) {
        folder = id;
        getPreferences(MODE_PRIVATE).edit().putString("lastCollection", id).apply();
    }

    private void showCollections() {
        List<String> ids = new ArrayList<>(index.folders.keySet());
        ids.add(0, "");
        List<String> names = new ArrayList<>(index.folders.values());
        names.add(0, "Cała biblioteka");
        TextView heading = text("Kolekcje", 16);
        heading.setTypeface(Typeface.DEFAULT, Typeface.BOLD);
        layout.addView(heading);
        collectionList = new ListView(this);
        collectionList.setContentDescription("Kolekcje");
        collectionList.setChoiceMode(ListView.CHOICE_MODE_SINGLE);
        collectionList.setAdapter(new ArrayAdapter<>(this, android.R.layout.simple_list_item_single_choice, names));
        int chosen = ids.indexOf(folder);
        collectionList.setItemChecked(chosen, true);
        collectionList.setSelection(chosen);
        collectionList.setOnItemClickListener((parent, view, position, rowId) -> {
            rememberCollection(ids.get(position));
            filter(true);
        });
        int maxRows = getResources().getConfiguration().screenHeightDp < 520 ? 1 : 3;
        layout.addView(collectionList, -1, dp(52 * Math.min(maxRows, names.size())));
    }

    private void filter(boolean top) {
        visible = index.select(query, folder, pdfOnly, order);
        adapter.notifyDataSetChanged();
        if (top) { selected = 0; list.setSelection(0); }
        String scope = folder.isEmpty() ? "Cała biblioteka" : index.folders.get(folder);
        count.setText(scope + (pdfOnly ? " · Z PDF" : "") + "\n" +
            (visible.isEmpty() ? "Brak wyników" : "Wyniki: " + visible.size()) + " · " + order.label);
        reset.setVisibility(query.isEmpty() && folder.isEmpty() && !pdfOnly && order == LibraryIndex.Order.TITLE ? View.GONE : View.VISIBLE);
    }

    private Spinner selector(LinearLayout form, String label, List<String> labels, int position) {
        TextView caption = text(label, 15);
        form.addView(caption);
        Spinner control = new Spinner(this);
        control.setContentDescription(label);
        ArrayAdapter<String> values = new ArrayAdapter<>(this, android.R.layout.simple_spinner_dropdown_item, labels);
        control.setAdapter(values); control.setSelection(position);
        form.addView(control); return control;
    }

    private void chooseView() {
        LinearLayout form = new LinearLayout(this);
        form.setOrientation(LinearLayout.VERTICAL);
        form.setPadding(dp(20),dp(12),dp(20),dp(8));
        List<String> sorts = new ArrayList<>();
        for (LibraryIndex.Order o : LibraryIndex.Order.values()) sorts.add(o.label);
        Spinner sorting = selector(form,"Sortowanie",sorts,order.ordinal());
        CheckBox pdf = new CheckBox(this); pdf.setText("Tylko z PDF"); pdf.setChecked(pdfOnly); form.addView(pdf);
        Set<String> pendingFields = new HashSet<>(rowFields);
        Button fields = new Button(this);
        fields.setText("Pola na liście");
        fields.setOnClickListener(v -> chooseFields(pendingFields));
        form.addView(fields, -2, -2);
        new AlertDialog.Builder(this).setTitle("Widok biblioteki").setView(form)
            .setNegativeButton("Anuluj",null).setPositiveButton("Zastosuj",(d,w) -> {
                order = LibraryIndex.Order.values()[sorting.getSelectedItemPosition()];
                saveRowFields(pendingFields);
                pdfOnly = pdf.isChecked(); filter(true);
            }).show();
    }

    void saveRowFields(Set<String> fields) {
        rowFields = new HashSet<>(fields);
        getPreferences(MODE_PRIVATE).edit().putStringSet("rowFields", rowFields).apply();
    }

    private void chooseFields(Set<String> pending) {
        List<String> keys = new ArrayList<>(index.fieldLabels.keySet());
        String[] labels = index.fieldLabels.values().toArray(new String[0]);
        boolean[] checked = new boolean[keys.size()];
        Set<String> draft = new HashSet<>(pending);
        for (int i = 0; i < checked.length; i++) checked[i] = draft.contains(keys.get(i));
        AlertDialog picker = new AlertDialog.Builder(this).setTitle("Pola na liście")
            .setMultiChoiceItems(labels, checked, (dialog, position, on) -> {
                if (on) draft.add(keys.get(position)); else draft.remove(keys.get(position));
                ((AlertDialog)dialog).getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(!Collections.disjoint(keys,draft));
            }).setNegativeButton("Anuluj",null).setPositiveButton("Gotowe",(dialog,w) -> {
                pending.clear(); pending.addAll(draft);
            }).show();
        picker.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(!Collections.disjoint(keys,draft));
    }

    private void details(JSONObject record) {
        JSONArray fields = record.optJSONArray("fields");
        StringBuilder description = new StringBuilder(record.optString("kind") + "  " + record.optString("year"));
        for (int i = 0; fields != null && i < fields.length(); i++) {
            JSONArray pair = fields.optJSONArray(i);
            if (pair != null) description.append("\n\n").append(pair.optString(0)).append(": ").append(pair.optString(1));
        }
        ScrollView scroll = new ScrollView(this);
        LinearLayout content = new LinearLayout(this);
        content.setOrientation(LinearLayout.VERTICAL);
        content.setPadding(dp(20),dp(8),dp(20),dp(8));
        scroll.addView(content);
        content.addView(text(description.toString(),16));
        AlertDialog dialog = new AlertDialog.Builder(this).setTitle(record.optString("title"))
            .setView(scroll).setNegativeButton("Zamknij", null).create();
        Set<String> paths = paths(record);
        if (paths.isEmpty()) content.addView(text("Brak załączników.", 14));
        for (String path : paths) {
            LinearLayout row = new LinearLayout(this);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.addView(text(path, 15), new LinearLayout.LayoutParams(0,-2,1));
            row.addView(attachmentButton(record, path, dialog),dp(48),dp(48));
            content.addView(row);
        }
        dialog.show();
    }

    private Set<String> paths(JSONObject record) {
        Set<String> paths = new TreeSet<>();
        JSONObject files = record.optJSONObject("files");
        if (files != null) files.keys().forEachRemaining(paths::add);
        JSONArray legacy = record.optJSONArray("pdfs");
        for (int i = 0; legacy != null && i < legacy.length(); i++) paths.add(legacy.optString(i));
        paths.remove("");
        return paths;
    }

    private String attachmentHash(JSONObject record, String path) {
        JSONObject files = record.optJSONObject("files");
        String hash = files == null ? "" : files.optString(path);
        return hash.isEmpty() ? getSharedPreferences("legacyAttachments", MODE_PRIVATE).getString(path,null) : hash;
    }

    ImageButton attachmentButton(JSONObject record, String path, AlertDialog dialog) {
        boolean saved = local.cached(path, attachmentHash(record,path)) != null;
        boolean pdf = LocalLibrary.isPdf(path);
        ImageButton button = new ImageButton(this);
        String action = saved ? (pdf ? "Czytaj PDF" : "Otwórz w innej aplikacji") : "Pobierz";
        button.setImageResource(saved ? (pdf ? R.drawable.ic_attachment_read : R.drawable.ic_attachment_external)
            : R.drawable.ic_attachment_download);
        button.setBackgroundResource(android.R.drawable.list_selector_background);
        button.setContentDescription(action + " · " + path);
        button.setTooltipText(button.getContentDescription());
        button.setFocusable(false);
        button.setOnClickListener(v -> {
            if (busy) return;
            if (dialog != null) dialog.dismiss();
            downloadDetails = dialog == null ? null : record;
            useAttachment(record,path);
        });
        return button;
    }

    Intent externalIntent(File cached, String path) {
        String name = new File(path).getName();
        int dot = name.lastIndexOf('.');
        String mime = dot < 0 ? null : android.webkit.MimeTypeMap.getSingleton()
            .getMimeTypeFromExtension(name.substring(dot + 1).toLowerCase(Locale.ROOT));
        android.net.Uri uri = androidx.core.content.FileProvider.getUriForFile(this, getPackageName()+".attachments", cached, name);
        return new Intent(Intent.ACTION_VIEW).setDataAndType(uri, mime == null ? "application/octet-stream" : mime)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
    }

    void useAttachment(JSONObject record, String path) {
        if (busy) return;
        pendingHash = attachmentHash(record,path);
        File cached = local.cached(path,pendingHash);
        if (cached == null) { authorize(path,true); return; }
        if (LocalLibrary.isPdf(path)) {
            try { openReader(cached); }
            catch (IOException e) {
                if (cached.delete()) adapter.notifyDataSetChanged();
                failed(e);
            }
        } else {
            try { startActivity(externalIntent(cached,path)); }
            catch (android.content.ActivityNotFoundException e) {
                working(false,"Brak aplikacji obsługującej plik " + new File(path).getName() + ".");
            }
        }
    }

    private void working(boolean value, String message) {
        if (pdfProgress != null) {
            layout.removeView(pdfProgress);
            pdfProgress = null;
        }
        busy = value;
        list.setEnabled(!value);
        refresh.setEnabled(!value);
        status.setText(message);
        status.setVisibility(View.VISIBLE);
    }

    void showPdfProgress(long received, long total) {
        if (pdfProgress == null) {
            pdfProgress = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
            pdfProgress.setContentDescription("Postęp pobierania pliku");
            layout.addView(pdfProgress, layout.indexOfChild(status) + 1);
        }
        pdfProgress.setIndeterminate(total <= 0);
        String downloaded = android.text.format.Formatter.formatShortFileSize(this, received);
        if (total > 0) {
            int percent = (int)Math.min(100, 100.0 * received / total);
            pdfProgress.setProgress(percent);
            status.setText("Pobieranie pliku · " + percent + "% · " + downloaded + " z " +
                android.text.format.Formatter.formatShortFileSize(this, total));
        } else status.setText("Pobieranie pliku · " + downloaded);
    }
    private void failed(Exception e) {
        working(false, "Nie udało się dokończyć operacji. " + (e.getLocalizedMessage() == null ? "" : e.getLocalizedMessage()));
    }
    private void authorizationFailed(Exception error) {
        String message = "Nie udało się połączyć z Google. ";
        if (error instanceof ApiException) {
            ApiException api = (ApiException) error;
            int code = api.getStatusCode();
            if (code == CommonStatusCodes.DEVELOPER_ERROR)
                message += "Sprawdź klienta OAuth typu Android dla " + getPackageName() + " i SHA-1 podpisu APK w projekcie Google Cloud wersji Windows. ";
            else if (code == CommonStatusCodes.CANCELED)
                message = "Google zamknęło wybór konta lub okno zgody. Możesz ponowić połączenie. ";
            message += "Google (" + code + "): " + (api.getStatusMessage() == null ? CommonStatusCodes.getStatusCodeString(code) : api.getStatusMessage());
        } else message += String.valueOf(error.getLocalizedMessage());
        working(false, message);
    }

    private void authorize(String pdf, boolean interactive) {
        if (busy) return;
        pendingPdf = pdf;
        working(true, "Łączenie z Dyskiem Google…");
        AuthorizationRequest request = AuthorizationRequest.builder().setRequestedScopes(Collections.singletonList(
            new Scope("https://www.googleapis.com/auth/drive.file"))).build();
        Identity.getAuthorizationClient(this).authorize(request)
            .addOnFailureListener(e -> { if (!isDestroyed() && !isFinishing()) authorizationFailed(e); })
            .addOnSuccessListener(result -> {
                if (isDestroyed() || isFinishing()) return;
                try {
                    if (!result.hasResolution()) { fetch(result); return; }
                    if (!interactive) {
                        working(false, "Google wymaga ponownego potwierdzenia dostępu. Dotknij przycisku powyżej.");
                        return;
                    }
                    startIntentSenderForResult(result.getPendingIntent().getIntentSender(), 1, null, 0, 0, 0);
                    awaitingConsent = true;
                } catch (Exception e) { authorizationFailed(e); }
            });
    }
    @Override protected void onActivityResult(int request, int code, Intent data) {
        super.onActivityResult(request, code, data);
        if (request != 1) return;
        awaitingConsent = false;
        if (data == null) {
            working(false, "Google zamknęło okno bez podania przyczyny. Spróbuj ponownie. Jeśli problem wraca, sprawdź rejestrację Android i podpis SHA-1 w projekcie Google Cloud wersji Windows.");
            return;
        }
        try { fetch(Identity.getAuthorizationClient(this).getAuthorizationResultFromIntent(data)); }
        catch (Exception e) { authorizationFailed(e); }
    }
    private void fetch(AuthorizationResult result) {
        String pdf = pendingPdf;
        pendingPdf = null;
        String hash = pendingHash;
        pendingHash = null;
        String token = result.getAccessToken();
        if (token == null || token.isEmpty()) {
            working(false, "Google nie przyznało dostępu do plików Librarian. Ponów połączenie i zaakceptuj dostęp do Dysku.");
            return;
        }
        connected = true;
        getPreferences(MODE_PRIVATE).edit().putBoolean("driveConnected", true).apply();
        refresh.setText("Odśwież z Dysku Google");
        DriveLibrary drive = new DriveLibrary(token);
        working(true, pdf == null ? "Pobieranie bibliografii…" : "Pobieranie pliku…");
        if (pdf != null) showPdfProgress(0, -1);
        worker.execute(() -> {
            try {
                if (pdf == null) {
                    LibraryIndex fresh = drive.publications(local);
                    runOnUiThread(() -> {
                        if (isDestroyed()) return;
                        getSharedPreferences("legacyAttachments", MODE_PRIVATE).edit().clear().apply();
                        showIndex(fresh);
                    });
                } else {
                    File file = drive.attachment(pdf, hash, local, (received, total) -> runOnUiThread(() -> {
                            if (!isDestroyed() && !isFinishing()) showPdfProgress(received, total);
                        }));
                    runOnUiThread(() -> {
                        if (isDestroyed() || isFinishing()) return;
                        if (hash == null || hash.isEmpty())
                            getSharedPreferences("legacyAttachments", MODE_PRIVATE).edit().putString(pdf,file.getName().substring(0,64)).apply();
                        working(false, "Pobrano " + new File(pdf).getName());
                        adapter.notifyDataSetChanged();
                        if (downloadDetails != null) details(downloadDetails);
                        downloadDetails = null;
                    });
                }
            } catch (Exception e) { runOnUiThread(() -> { if (!isDestroyed()) failed(e); }); }
        });
    }

    private void openReader(File file) throws IOException {
        pages = new PageAdapter(file);
        openFile = file;
        busy = false;
        screen();
        layout.setPadding(0,0,0,0);
        readerBack = new Button(this);
        readerBack.setText("Wróć do biblioteki");
        readerBack.setOnClickListener(v -> closeReader());
        layout.addView(readerBack, -2, -2);
        list = new ListView(this);
        list.setDividerHeight(dp(3));
        layout.addView(list, -1, -1);
        list.setAdapter(pages);
        list.setOnItemClickListener((parent, view, position, id) -> setReaderControls(!controlsHidden));
        int page = Math.max(0, Math.min(pages.getCount()-1, getPreferences(0).getInt("page/" + file.getName(), 0)));
        float offset = getPreferences(0).getFloat("offset/" + file.getName(), 0);
        restoringPosition = true;
        ListView reader = list;
        reader.getViewTreeObserver().addOnGlobalLayoutListener(new ViewTreeObserver.OnGlobalLayoutListener() {
            public void onGlobalLayout() {
                reader.getViewTreeObserver().removeOnGlobalLayoutListener(this);
                if (pages == null || reader != list) return;
                reader.setSelectionFromTop(page, -Math.round(offset * pages.pageHeight(page,reader.getWidth())));
                reader.post(() -> { if (reader == list) restoringPosition = false; });
            }
        });
        reader.setOnScrollListener(new AbsListView.OnScrollListener() {
            public void onScroll(AbsListView v,int first,int count,int total) {}
            public void onScrollStateChanged(AbsListView v,int state) {
                if (state == SCROLL_STATE_IDLE) savePosition();
            }
        });
    }

    private void savePosition() {
        if (pages == null || restoringPosition || list.getChildCount() == 0) return;
        View first = list.getChildAt(0);
        if (first.getHeight() == 0) return;
        float offset = Math.max(0f, Math.min(1f, (list.getPaddingTop() - first.getTop()) / (float)first.getHeight()));
        getPreferences(0).edit().putInt("page/" + openFile.getName(), list.getFirstVisiblePosition())
            .putFloat("offset/" + openFile.getName(), offset).apply();
    }

    private void setReaderControls(boolean hidden) {
        controlsHidden = hidden;
        readerBack.setVisibility(hidden ? View.GONE : View.VISIBLE);
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController controller = getWindow().getInsetsController();
            if (controller != null) {
                controller.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                if (hidden) controller.hide(WindowInsets.Type.systemBars());
                else controller.show(WindowInsets.Type.systemBars());
            }
        } else {
            getWindow().getDecorView().setSystemUiVisibility(hidden ? View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY |
                View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION : View.SYSTEM_UI_FLAG_VISIBLE);
        }
    }

    @Override public void onPause() { savePosition(); super.onPause(); }
    private void release() {
        if (pages != null) {
            savePosition();
            if (controlsHidden) setReaderControls(false);
            list.setOnScrollListener(null);
            list.setAdapter(null);
            try { pages.close(); } catch (IOException ignored) {}
            pages = null; openFile = null;
        }
    }
    private void closeReader() { release(); showLibrary(); }
    @Override public void onBackPressed() {
        if (pages != null) closeReader(); else super.onBackPressed();
    }
    @Override public void onDestroy() { release(); worker.shutdownNow(); super.onDestroy(); }
}
