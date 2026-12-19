package pl.khuzzuk.librarian;

import android.graphics.Bitmap;
import android.graphics.Color;
import android.graphics.pdf.PdfRenderer;
import android.os.ParcelFileDescriptor;
import android.view.*;
import android.widget.*;
import java.io.*;

final class PageAdapter extends BaseAdapter implements Closeable {
    private final PdfRenderer renderer;
    private final ParcelFileDescriptor fd;
    PageAdapter(File file) throws IOException {
        fd = ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY);
        try { renderer = new PdfRenderer(fd); }
        catch (RuntimeException | IOException e) { fd.close(); throw e; }
    }
    public int getCount() { return renderer.getPageCount(); }
    int pageHeight(int i, int width) {
        try (PdfRenderer.Page page = renderer.openPage(i)) {
            return Math.max(1, (int)Math.round(width * (double)page.getHeight() / page.getWidth()));
        }
    }
    public Object getItem(int i) { return i; }
    public long getItemId(int i) { return i; }
    public View getView(int i, View reuse, ViewGroup parent) {
        ImageView view = reuse instanceof ImageView ? (ImageView) reuse : new ImageView(parent.getContext());
        try (PdfRenderer.Page page = renderer.openPage(i)) {
            int width = Math.max(1, parent.getWidth());
            double ratio = page.getHeight() / (double) page.getWidth();
            int pixelWidth = Math.max(1, (int) Math.min(Math.min(width, 1800), Math.min(4096 / ratio, Math.sqrt(3200000 / ratio))));
            int height = Math.max(1, (int) Math.round(pixelWidth * ratio));
            Bitmap image = Bitmap.createBitmap(pixelWidth, height, Bitmap.Config.ARGB_8888);
            image.eraseColor(Color.WHITE);
            page.render(image, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY);
            view.setScaleType(ImageView.ScaleType.FIT_XY);
            view.setLayoutParams(new AbsListView.LayoutParams(-1, Math.max(1, (int) Math.round(width * ratio))));
            view.setImageBitmap(image);
            view.setContentDescription("Strona " + (i + 1) + " z " + getCount());
            return view;
        }
    }
    public void close() throws IOException { renderer.close(); fd.close(); }
}
