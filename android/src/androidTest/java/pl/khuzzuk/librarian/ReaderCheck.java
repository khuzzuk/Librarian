package pl.khuzzuk.librarian;

import android.app.*;
import android.content.Intent;
import android.graphics.drawable.AdaptiveIconDrawable;
import android.graphics.pdf.PdfDocument;
import android.net.Uri;
import android.os.Bundle;
import android.widget.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import org.json.*;

public final class ReaderCheck extends Instrumentation {
    @Override public void onCreate(Bundle args) { super.onCreate(args); start(); }

    @Override public void onStart() {
        Bundle result = new Bundle();
        File file = null;
        try {
            checkFirstConnection();
            checkTransfer();
            int[] downloads = {0};
            DriveLibrary service = new DriveLibrary("test") {
                @Override void download(String url, OutputStream out, Progress progress) throws IOException {
                    Uri uri = Uri.parse(url);
                    if ("media".equals(uri.getQueryParameter("alt"))) {
                        if (uri.getPath().endsWith("/book")) {
                            downloads[0]++;
                            PdfDocument doc = new PdfDocument();
                            try {
                                for (int i = 1; i <= 3; i++) doc.finishPage(doc.startPage(new PdfDocument.PageInfo.Builder(100, 150, i).create()));
                                doc.writeTo(out);
                            } finally { doc.close(); }
                        } else out.write("{\"version\":1,\"publications\":[{\"title\":\"Książka\",\"pdfs\":[\"0001.pdf\"]}]}".getBytes(StandardCharsets.UTF_8));
                    } else {
                        String q = uri.getQueryParameter("q");
                        boolean folder = q.contains("'Librarian'") || q.contains("name = 'Katalog'");
                        String id = q.contains("name = '0001.pdf'") ? "book" : "node";
                        String body = "{\"files\":[{\"id\":\"" + id + "\",\"mimeType\":\"" + (folder ? "application/vnd.google-apps.folder" : "application/octet-stream") + "\"}]}";
                        out.write(body.getBytes(StandardCharsets.UTF_8));
                    }
                }
            };
            File store = java.nio.file.Files.createTempDirectory(getTargetContext().getCacheDir().toPath(),"local-").toFile();
            LocalLibrary local = new LocalLibrary(store);
            JSONObject publication = service.publications(local).select("", "", false, LibraryIndex.Order.TITLE).get(0).record;
            if (downloads[0] != 0 || !publication.getString("title").equals("Książka")) throw new AssertionError("indeks");
            String path = publication.getJSONArray("pdfs").getString(0);
            file = service.attachment(path,null,local,(received,total) -> {});
            String hash = file.getName().substring(0,64);
            LocalLibrary reopened = new LocalLibrary(store);
            if (reopened.loadIndex() == null || !service.attachment(path,hash,reopened,(n,t) -> {}).equals(file) || downloads[0]!=1)
                throw new AssertionError("ponowne otwarcie");
            try {
                reopened.obtain(path,"0000000000000000000000000000000000000000000000000000000000000000", out -> out.write(42));
                throw new AssertionError("zła suma została przyjęta");
            } catch (IOException expected) {}
            if (store.listFiles((dir,name) -> name.endsWith(".part")).length != 0 || !file.isFile()) throw new AssertionError("niepełny zapis");
            try (PageAdapter pages = new PageAdapter(file)) {
                if (downloads[0] != 1 || pages.getCount() != 3) throw new AssertionError("PDF");
                Throwable[] error = {null};
                runOnMainSync(() -> {
                    try {
                        ListView list = new ListView(getTargetContext());
                        list.layout(0,0,320,640);
                        ImageView first = (ImageView) pages.getView(0, null, list);
                        ImageView last = (ImageView) pages.getView(2, first, list);
                        if (!last.getContentDescription().equals("Strona 3 z 3") || last.getLayoutParams().height != 480)
                            throw new AssertionError("strony");
                    } catch (Throwable t) { error[0] = t; }
                });
                if (error[0] != null) throw new AssertionError(error[0]);
            }
            checkReadingPlace(file,hash);
            result.putString("stream", "OK: jedna kopia PDF, wznowienie wewnątrz strony, dwa stuknięcia, biblioteka i czytnik.");
            finish(Activity.RESULT_OK, result);
        } catch (Throwable t) {
            result.putString("stream", android.util.Log.getStackTraceString(t));
            finish(Activity.RESULT_CANCELED, result);
        } finally { if (file != null) file.delete(); }
    }

    private void checkReadingPlace(File sample,String hash) throws Exception {
        File cached = new File(getTargetContext().getFilesDir(),sample.getName());
        java.nio.file.Files.copy(sample.toPath(),cached.toPath(),java.nio.file.StandardCopyOption.REPLACE_EXISTING);
        JSONObject record = new JSONObject().put("files", new JSONObject().put("sample.pdf",hash));
        Intent launch = new Intent(getTargetContext(),LibraryActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        try {
            for (int attempt=0;attempt<2;attempt++) {
                LibraryActivity activity = (LibraryActivity)startActivitySync(launch);
                if (attempt == 0) checkAttachmentActions(activity,record);
                runOnMainSync(() -> activity.useAttachment(record,"sample.pdf"));
                waitForIdleSync();
                LinearLayout screen = (LinearLayout)((android.view.ViewGroup)activity.findViewById(android.R.id.content)).getChildAt(0);
                ListView reader = (ListView)screen.getChildAt(1);
                if (attempt==0) {
                    tapPage(reader, screen.getChildAt(0), android.view.View.GONE);
                    tapPage(reader, screen.getChildAt(0), android.view.View.VISIBLE);
                    runOnMainSync(() -> {
                        reader.setSelectionFromTop(1,-120);
                    });
                    waitForIdleSync();
                }
                runOnMainSync(() -> {
                    if (reader.getFirstVisiblePosition()!=1 || Math.abs(reader.getChildAt(0).getTop()+120)>2)
                        throw new AssertionError("miejsce lektury: " + reader.getFirstVisiblePosition() + " / " + reader.getChildAt(0).getTop());
                    activity.onBackPressed(); activity.finish();
                });
                waitForIdleSync();
            }
        } finally { cached.delete(); }
    }

    private void checkAttachmentActions(LibraryActivity activity, JSONObject pdfRecord) throws Exception {
        String path = "Dodatki/Opis testowy.TXT";
        String data = "Test załącznika " + System.nanoTime();
        byte[] bytes = data.getBytes(StandardCharsets.UTF_8);
        StringBuilder hash = new StringBuilder();
        for (byte b : java.security.MessageDigest.getInstance("SHA-256").digest(bytes))
            hash.append(String.format(java.util.Locale.ROOT,"%02x", b & 255));
        JSONObject record = new JSONObject().put("files", new JSONObject().put(path,hash.toString()));
        LocalLibrary library = new LocalLibrary(activity.getFilesDir());
        runOnMainSync(() -> {
            if (!activity.attachmentButton(record,path,null).getContentDescription().toString().startsWith("Pobierz")
                || !activity.attachmentButton(pdfRecord,"sample.pdf",null).getContentDescription().toString().startsWith("Czytaj PDF"))
                throw new AssertionError("Akcje przed pobraniem");
        });
        File file = library.obtain(path,hash.toString(), out -> out.write(bytes));
        try {
            library.obtain(path,hash.toString(), out -> { throw new AssertionError("Ponowny transfer"); });
            runOnMainSync(() -> {
                if (!activity.attachmentButton(record,path,null).getContentDescription().toString().startsWith("Otwórz w innej aplikacji"))
                    throw new AssertionError("Akcja po pobraniu");
            });
            Intent intent = activity.externalIntent(file,path);
            if (!Intent.ACTION_VIEW.equals(intent.getAction()) || !"text/plain".equals(intent.getType())
                || intent.getFlags() != Intent.FLAG_GRANT_READ_URI_PERMISSION) throw new AssertionError("Intencja");
            try (android.database.Cursor cursor = activity.getContentResolver().query(intent.getData(),
                    new String[]{android.provider.OpenableColumns.DISPLAY_NAME},null,null,null);
                 InputStream stream = activity.getContentResolver().openInputStream(intent.getData())) {
                if (!cursor.moveToFirst() || !"Opis testowy.TXT".equals(cursor.getString(0))
                    || !java.util.Arrays.equals(bytes,new java.io.DataInputStream(stream).readNBytes(bytes.length)))
                    throw new AssertionError("Udostępniony załącznik");
            }
        } finally { file.delete(); }
    }

    private void tapPage(ListView reader, android.view.View menu, int expectedVisibility) {
        int[] point = new int[2];
        runOnMainSync(() -> reader.getLocationOnScreen(point));
        long start = android.os.SystemClock.uptimeMillis();
        for (int action : new int[]{android.view.MotionEvent.ACTION_DOWN, android.view.MotionEvent.ACTION_UP}) {
            android.view.MotionEvent event = android.view.MotionEvent.obtain(start, android.os.SystemClock.uptimeMillis(),
                action, point[0]+reader.getWidth()/2f, point[1]+reader.getHeight()/2f, 0);
            sendPointerSync(event);
            event.recycle();
        }
        boolean[] changed = {false};
        while (android.os.SystemClock.uptimeMillis() - start < 2000) {
            runOnMainSync(() -> changed[0] = menu.getVisibility()==expectedVisibility);
            if (changed[0]) { waitForIdleSync(); return; }
            android.os.SystemClock.sleep(20);
        }
        throw new AssertionError("stuknięcie nie przełączyło menu");
    }

    private void checkTransfer() throws IOException {
        byte[] source = new byte[150000];
        for (long size : new long[]{source.length,-1}) {
            java.util.List<Long> updates = new java.util.ArrayList<>();
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            DriveLibrary.transfer(new ByteArrayInputStream(source),out,size,(received,total) -> {
                if (total != size) throw new AssertionError("rozmiar transferu");
                updates.add(received);
            });
            if (out.size() != source.length || updates.get(0) != 0 || !updates.contains(65536L)
                || updates.get(updates.size()-1) != source.length) throw new AssertionError("postęp transferu");
        }
        try {
            DriveLibrary.transfer(new ByteArrayInputStream(source),new ByteArrayOutputStream(),source.length+1,(n,total) -> {});
            throw new AssertionError("niepełny transfer");
        } catch (EOFException expected) {}
    }

    private void checkFirstConnection() {
        Intent launch = new Intent(getTargetContext(), LibraryActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        LibraryActivity activity = (LibraryActivity) startActivitySync(launch);
        Throwable[] failure = {null};
        runOnMainSync(() -> {
            try {
                if (!(activity.getApplicationInfo().loadIcon(activity.getPackageManager()) instanceof AdaptiveIconDrawable))
                    throw new AssertionError("ikona launchera");
                LinearLayout screen = (LinearLayout) ((android.view.ViewGroup) activity.findViewById(android.R.id.content)).getChildAt(0);
                Button connect = (Button) screen.getChildAt(1);
                TextView status = (TextView) screen.getChildAt(2);
                if (!connect.isEnabled() || !connect.getText().equals("Połącz z Dyskiem Google")) throw new AssertionError("pierwszy start");
                activity.onActivityResult(1, Activity.RESULT_CANCELED, new Intent());
                if (!status.getText().toString().contains("Google (")) throw new AssertionError(status.getText());
                activity.onActivityResult(1, Activity.RESULT_CANCELED, null);
                if (!connect.isEnabled() || !status.getText().toString().contains("bez podania przyczyny")) throw new AssertionError("ponowienie");
                checkLibrary(activity);
            } catch (Throwable t) { failure[0] = t; }
            finally { activity.finish(); }
        });
        if (failure[0] != null) throw new AssertionError(failure[0]);
        waitForIdleSync();
        LibraryActivity reopened = (LibraryActivity) startActivitySync(launch);
        runOnMainSync(() -> {
            try {
                reopened.showIndex(fixture());
                LinearLayout root = (LinearLayout)((android.view.ViewGroup)reopened.findViewById(android.R.id.content)).getChildAt(0);
                ListView folders = (ListView)root.getChildAt(3);
                ListView rows = (ListView)root.getChildAt(6);
                if (folders.getCheckedItemPosition()!=2 || rows.getCount()!=1) throw new AssertionError("kolekcja po restarcie");
                LinearLayout row = (LinearLayout)rows.getAdapter().getView(0,null,rows);
                LinearLayout fields = (LinearLayout)row.getChildAt(0);
                if (fields.getChildAt(0).getVisibility()!=android.view.View.GONE ||
                    !((TextView)fields.getChildAt(3)).getText().toString().contains("Archiwum miejskie")) throw new AssertionError("pola po restarcie");
                reopened.showPdfProgress(500,1000);
                ProgressBar progress = (ProgressBar)root.getChildAt(2);
                if (progress.isIndeterminate() || progress.getProgress()!=50) throw new AssertionError("pasek 50%");
                reopened.showPdfProgress(700,-1);
                if (!progress.isIndeterminate()) throw new AssertionError("nieznana długość");
                reopened.showIndex(new LibraryIndex(new JSONObject("{publications:[]}")));
                if (!reopened.getPreferences(0).getString("lastCollection","x").isEmpty()) throw new AssertionError("usunięta kolekcja");
            } catch (Throwable t) { failure[0] = t; }
            finally {
                reopened.getPreferences(0).edit().remove("rowFields").remove("lastCollection").apply();
                reopened.finish();
            }
        });
        if (failure[0] != null) throw new AssertionError(failure[0]);
    }

    private LibraryIndex fixture() throws Exception {
        JSONObject source = new JSONObject("{collections:[{id:'P',name:'Historia'},{id:'K',name:'Miasta',parent:'P'}],publications:[" +
            "{title:'Życie w Łodzi',year:'2010',added:'2026-01-02',collections:['K'],pdfs:['1.pdf','2.pdf'],fields:[['Autorka','Ewa Maj']],zotero:{data:{abstractNote:'Archiwum miejskie',tags:[{tag:'Przemysł'}]}}}," +
            "{title:'Atlas',year:'2024',added:'2025-01-01',collections:['P'],pdfs:[],fields:[]}]}");
        return new LibraryIndex(source);
    }
    private void checkLibrary(LibraryActivity activity) throws Exception {
        LibraryIndex bookcase = fixture();
        if (bookcase.select("lodz MAJ archiwum przemysl","P",true,LibraryIndex.Order.TITLE).size() != 1
            || !bookcase.select("atlas","P",true,LibraryIndex.Order.TITLE).isEmpty()
            || !bookcase.select("","",false,LibraryIndex.Order.YEAR).get(0).title.equals("Atlas")
            || !bookcase.select("","",false,LibraryIndex.Order.ADDED).get(0).title.equals("Życie w Łodzi"))
            throw new AssertionError("filtry i kolejność");
        activity.showIndex(bookcase);
        LinearLayout root = (LinearLayout)((android.view.ViewGroup)activity.findViewById(android.R.id.content)).getChildAt(0);
        EditText search = (EditText)((LinearLayout)root.getChildAt(4)).getChildAt(0);
        ListView list = (ListView)root.getChildAt(6);
        search.setText("lodz");
        if (list.getCount() != 1 || !((LibraryIndex.Entry)list.getItemAtPosition(0)).authors.equals("Ewa Maj"))
            throw new AssertionError("wynik na ekranie");
        LinearLayout row = (LinearLayout) list.getAdapter().getView(0,null,list);
        LinearLayout fields = (LinearLayout) row.getChildAt(0);
        LinearLayout actions = (LinearLayout) row.getChildAt(1);
        TextView title = (TextView) fields.getChildAt(0);
        title.setText("Długi tytuł publikacji naukowej z opisem materiałów pomocniczych do pobrania");
        int width = Math.round(240 * activity.getResources().getDisplayMetrics().density);
        row.measure(android.view.View.MeasureSpec.makeMeasureSpec(width,android.view.View.MeasureSpec.EXACTLY),0);
        row.layout(0,0,width,row.getMeasuredHeight());
        if (fields.getRight() > actions.getLeft() || actions.getRight() != width - row.getPaddingRight()
            || title.getLineCount() < 2 || actions.getChildCount()!=2
            || actions.getChildAt(1).getTop() < actions.getChildAt(0).getBottom()) throw new AssertionError("Układ dwóch kolumn");
        search.setText("Atlas");
        list.getAdapter().getView(0,row,list);
        if (actions.getChildCount()!=0) throw new AssertionError("Ikony poprzedniego opisu");
        search.setText("brakpasujacegoopisu");
        if (list.getCount() != 0) throw new AssertionError("pusta lista");
        ((LinearLayout)root.getChildAt(5)).getChildAt(1).performClick();
        if (list.getCount() != 2 || !((LibraryIndex.Entry)list.getItemAtPosition(0)).title.equals("Atlas"))
            throw new AssertionError("wyczyszczenie");
        ListView folders = (ListView)root.getChildAt(3);
        folders.performItemClick(null,2,2);
        if (list.getCount()!=1 || !activity.getPreferences(0).getString("lastCollection","").equals("K")) throw new AssertionError("wybór kolekcji");
        activity.saveRowFields(java.util.Collections.singleton("field/Abstrakt"));
    }
}
