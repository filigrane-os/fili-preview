/* The C side of Épreuve over MuPDF. MuPDF reports its errors by longjmp (fz_try / fz_catch), which Rust code cannot be
 * crossed by: every call that can throw runs here inside fz_try, and a failure returns NULL or -1 with the message kept in a
 * thread-local buffer (ep_last_error). Since MuPDF 1.24 a catch must report or ignore its error, or dropping the context
 * prints "UNHANDLED EXCEPTION": each catch calls fz_ignore_error once the message is copied.
 *
 * Nothing here keeps state between two calls but the objects the Rust side owns (context, documents). One context per
 * thread: src/doc/engine.rs runs every call on its worker thread. Strings and arrays returned are malloc'd: ep_free (and
 * ep_free_outline / ep_free_links for arrays that hold strings). */
#include <mupdf/fitz.h>
#include <mupdf/pdf.h>
#include <string.h>
#include <stdlib.h>

static __thread char last_error[512];

const char *ep_last_error(void) { return last_error; }

static void fail(fz_context *ctx)
{
	const char *m = fz_caught_message(ctx);
	strncpy(last_error, m ? m : "unknown error", sizeof last_error - 1);
	last_error[sizeof last_error - 1] = 0;
	fz_ignore_error(ctx);
}

static char *dup(const char *s)
{
	if (!s)
		return NULL;
	size_t n = strlen(s) + 1;
	char *d = malloc(n);
	if (d)
		memcpy(d, s, n);
	return d;
}

void ep_free(void *p) { free(p); }

/* ---- Context and document ------------------------------------------------------------------------------------- */

fz_context *ep_new_context(void)
{
	/* 64 MB of resource cache (fonts, decoded images): the pages themselves are cached by the Rust side */
	fz_context *ctx = fz_new_context(NULL, NULL, 64 << 20);
	if (!ctx) {
		strcpy(last_error, "cannot create the MuPDF context");
		return NULL;
	}
	fz_try(ctx) fz_register_document_handlers(ctx);
	fz_catch(ctx) {
		fail(ctx);
		fz_drop_context(ctx);
		return NULL;
	}
	return ctx;
}

void ep_drop_context(fz_context *ctx) { fz_drop_context(ctx); }

const char *ep_version(void) { return FZ_VERSION; }

/* Opens a document; a reflowable one (EPUB, FB2, MOBI, HTML) is laid out on pages of w x h points with text of em points */
fz_document *ep_open(fz_context *ctx, const char *path, float w, float h, float em)
{
	fz_document *doc = NULL;
	fz_var(doc);
	fz_try(ctx) {
		doc = fz_open_document(ctx, path);
		if (fz_is_document_reflowable(ctx, doc))
			fz_layout_document(ctx, doc, w, h, em);
	}
	fz_catch(ctx) {
		fz_drop_document(ctx, doc);
		fail(ctx);
		return NULL;
	}
	return doc;
}

/* An HTML document held in memory, laid out like above; what it refers to (pictures, a font) is read from the folder `dir` */
fz_document *ep_open_html(fz_context *ctx, const char *html, size_t len, const char *dir, float w, float h, float em)
{
	fz_document *doc = NULL;
	fz_stream *stm = NULL;
	fz_archive *base = NULL;
	fz_var(doc);
	fz_var(stm);
	fz_var(base);
	fz_try(ctx) {
		base = fz_open_directory(ctx, dir);
		stm = fz_open_memory(ctx, (const unsigned char *)html, len);
		doc = fz_open_document_with_stream_and_dir(ctx, "text.html", stm, base);
		fz_layout_document(ctx, doc, w, h, em);
	}
	fz_always(ctx) {
		fz_drop_stream(ctx, stm);
		fz_drop_archive(ctx, base);
	}
	fz_catch(ctx) {
		fz_drop_document(ctx, doc);
		fail(ctx);
		return NULL;
	}
	return doc;
}

/* A new empty PDF (extracting pages, merging, an image turned into a PDF) */
fz_document *ep_new_pdf(fz_context *ctx)
{
	pdf_document *pdf = NULL;
	fz_var(pdf);
	fz_try(ctx) pdf = pdf_create_document(ctx);
	fz_catch(ctx) {
		fail(ctx);
		return NULL;
	}
	return (fz_document *)pdf;
}

void ep_drop_doc(fz_context *ctx, fz_document *doc) { fz_drop_document(ctx, doc); }

int ep_relayout(fz_context *ctx, fz_document *doc, float w, float h, float em)
{
	fz_try(ctx) {
		if (fz_is_document_reflowable(ctx, doc))
			fz_layout_document(ctx, doc, w, h, em);
	}
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

int ep_needs_password(fz_context *ctx, fz_document *doc)
{
	int r = -1;
	fz_var(r);
	fz_try(ctx) r = fz_needs_password(ctx, doc);
	fz_catch(ctx) fail(ctx);
	return r;
}

int ep_authenticate(fz_context *ctx, fz_document *doc, const char *password)
{
	int r = -1;
	fz_var(r);
	fz_try(ctx) r = fz_authenticate_password(ctx, doc, password);
	fz_catch(ctx) fail(ctx);
	return r;
}

int ep_count(fz_context *ctx, fz_document *doc)
{
	int n = -1;
	fz_var(n);
	fz_try(ctx) n = fz_count_pages(ctx, doc);
	fz_catch(ctx) fail(ctx);
	return n;
}

int ep_is_pdf(fz_context *ctx, fz_document *doc) { return pdf_document_from_fz_document(ctx, doc) != NULL; }

/* Size of a page in points, after its own rotation (the /Rotate of a PDF): out = x0 y0 x1 y1 */
int ep_page_bounds(fz_context *ctx, fz_document *doc, int number, float *out)
{
	fz_page *page = NULL;
	fz_var(page);
	fz_try(ctx) {
		page = fz_load_page(ctx, doc, number);
		fz_rect r = fz_bound_page(ctx, page);
		out[0] = r.x0, out[1] = r.y0, out[2] = r.x1, out[3] = r.y1;
	}
	fz_always(ctx) fz_drop_page(ctx, page);
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

/* Width and height of pages 0..n-1 into out[2i], out[2i+1], as fz_bound_page gives them (crop box, rotation, user unit). A PDF
 * reads them from its page tree without loading the pages (their annotations, resources): opening a book of thousands of
 * pages costs milliseconds. Other documents load each page. A page that fails gets 0 x 0 (the caller puts a default). */
int ep_page_sizes(fz_context *ctx, fz_document *doc, int n, float *out)
{
	pdf_document *pdf = pdf_document_from_fz_document(ctx, doc);
	for (int i = 0; i < n; i++) {
		fz_page *page = NULL;
		fz_var(page);
		out[2 * i] = out[2 * i + 1] = 0;
		fz_try(ctx) {
			fz_rect r;
			if (pdf) {
				fz_matrix ctm;
				pdf_obj *obj = pdf_lookup_page_obj(ctx, pdf, i);
				pdf_page_obj_transform_box(ctx, obj, &r, &ctm, FZ_CROP_BOX);
				r = fz_transform_rect(r, ctm);
			} else {
				page = fz_load_page(ctx, doc, i);
				r = fz_bound_page(ctx, page);
			}
			out[2 * i] = r.x1 - r.x0;
			out[2 * i + 1] = r.y1 - r.y0;
		}
		fz_always(ctx) fz_drop_page(ctx, page);
		fz_catch(ctx) fz_ignore_error(ctx);
	}
	return 0;
}

/* Value of a metadata key (format, encryption, info:Title, info:Author...), malloc'd, NULL when absent */
char *ep_metadata(fz_context *ctx, fz_document *doc, const char *key)
{
	char buf[1024];
	int n = -1;
	fz_var(n);
	fz_try(ctx) n = fz_lookup_metadata(ctx, doc, key, buf, sizeof buf);
	fz_catch(ctx) {
		fail(ctx);
		return NULL;
	}
	if (n <= 0 || !buf[0])
		return NULL;
	return dup(buf);
}

/* ---- Rendering ----------------------------------------------------------------------------------------------- */

/* Renders a page at `scale` pixels per point, turned by `rotate` degrees (0, 90, 180, 270), into premultiplied RGBA on
 * white. With cw > 0 only the clip (cx, cy, cw, ch), in pixels of the whole turned page, is drawn: the tiles of a big zoom.
 * Returns a malloc'd buffer of w * h * 4 bytes. */
unsigned char *ep_render(fz_context *ctx, fz_document *doc, int number, float scale, int rotate, int cx, int cy, int cw,
	int ch, int *w, int *h)
{
	fz_page *page = NULL;
	fz_pixmap *pix = NULL;
	fz_device *dev = NULL;
	unsigned char *out = NULL;
	fz_var(page);
	fz_var(pix);
	fz_var(dev);
	fz_var(out);
	fz_try(ctx) {
		page = fz_load_page(ctx, doc, number);
		fz_rect bounds = fz_bound_page(ctx, page);
		fz_matrix ctm = fz_pre_rotate(fz_scale(scale, scale), rotate);
		fz_irect whole = fz_round_rect(fz_transform_rect(bounds, ctm));
		/* the page starts at 0,0 in pixels */
		ctm = fz_concat(ctm, fz_translate(-whole.x0, -whole.y0));
		fz_irect area = fz_make_irect(0, 0, whole.x1 - whole.x0, whole.y1 - whole.y0);
		if (cw > 0 && ch > 0)
			area = fz_intersect_irect(area, fz_make_irect(cx, cy, cx + cw, cy + ch));
		if (fz_is_empty_irect(area))
			fz_throw(ctx, FZ_ERROR_ARGUMENT, "empty area");
		pix = fz_new_pixmap_with_bbox(ctx, fz_device_rgb(ctx), area, NULL, 1);
		fz_clear_pixmap_with_value(ctx, pix, 255);
		dev = fz_new_draw_device(ctx, fz_identity, pix);
		fz_run_page(ctx, page, dev, ctm, NULL);
		fz_close_device(ctx, dev);
		*w = fz_pixmap_width(ctx, pix);
		*h = fz_pixmap_height(ctx, pix);
		size_t stride = fz_pixmap_stride(ctx, pix), row = (size_t)*w * 4;
		out = malloc(row * *h);
		if (!out)
			fz_throw(ctx, FZ_ERROR_SYSTEM, "out of memory");
		unsigned char *src = fz_pixmap_samples(ctx, pix);
		for (int y = 0; y < *h; y++)
			memcpy(out + row * y, src + stride * y, row);
	}
	fz_always(ctx) {
		fz_drop_device(ctx, dev);
		fz_drop_pixmap(ctx, pix);
		fz_drop_page(ctx, page);
	}
	fz_catch(ctx) {
		free(out);
		fail(ctx);
		return NULL;
	}
	return out;
}

/* ---- Text ---------------------------------------------------------------------------------------------------- */

typedef struct {
	int c;
	int line;
	float x0, y0, x1, y1;
} ep_char;

typedef struct {
	ep_char *v;
	int n, cap, line;
} char_list;

static void push_char(fz_context *ctx, char_list *l, int c, fz_rect r)
{
	if (l->n == l->cap) {
		int cap = l->cap ? l->cap * 2 : 1024;
		ep_char *v = realloc(l->v, cap * sizeof *v);
		if (!v)
			fz_throw(ctx, FZ_ERROR_SYSTEM, "out of memory");
		l->v = v, l->cap = cap;
	}
	l->v[l->n++] = (ep_char){c, l->line, r.x0, r.y0, r.x1, r.y1};
}

static void walk_blocks(fz_context *ctx, fz_stext_block *b, char_list *l)
{
	for (; b; b = b->next) {
		if (b->type == FZ_STEXT_BLOCK_STRUCT && b->u.s.down)
			walk_blocks(ctx, b->u.s.down->first_block, l);
		if (b->type != FZ_STEXT_BLOCK_TEXT)
			continue;
		for (fz_stext_line *line = b->u.t.first_line; line; line = line->next) {
			for (fz_stext_char *ch = line->first_char; ch; ch = ch->next)
				push_char(ctx, l, ch->c, fz_rect_from_quad(ch->quad));
			/* the end of a line reads as a space (a newline after the last line of a block) */
			fz_rect end = line->bbox;
			end.x0 = end.x1;
			push_char(ctx, l, line->next ? ' ' : '\n', end);
			l->line++;
		}
	}
}

/* The characters of a page in reading order with their boxes (points, unrotated page), lines numbered */
ep_char *ep_chars(fz_context *ctx, fz_document *doc, int number, int *n)
{
	fz_page *page = NULL;
	fz_stext_page *text = NULL;
	char_list l = {0};
	fz_var(page);
	fz_var(text);
	fz_var(l);
	*n = 0;
	fz_try(ctx) {
		page = fz_load_page(ctx, doc, number);
		fz_stext_options opts = {0};
		opts.flags = FZ_STEXT_DEHYPHENATE;
		text = fz_new_stext_page_from_page(ctx, page, &opts);
		walk_blocks(ctx, text->first_block, &l);
	}
	fz_always(ctx) {
		fz_drop_stext_page(ctx, text);
		fz_drop_page(ctx, page);
	}
	fz_catch(ctx) {
		free(l.v);
		fail(ctx);
		return NULL;
	}
	*n = l.n;
	/* a page without text is an empty list, not a failure */
	return l.v ? l.v : calloc(1, sizeof(ep_char));
}

/* ---- Outline and links --------------------------------------------------------------------------------------- */

typedef struct {
	int level;
	int page;
	float y;
	char *title;
	char *uri;
} ep_outline;

typedef struct {
	ep_outline *v;
	int n, cap;
} outline_list;

static void walk_outline(fz_context *ctx, fz_document *doc, fz_outline *o, int level, outline_list *l)
{
	for (; o; o = o->next) {
		if (l->n == l->cap) {
			int cap = l->cap ? l->cap * 2 : 64;
			ep_outline *v = realloc(l->v, cap * sizeof *v);
			if (!v)
				fz_throw(ctx, FZ_ERROR_SYSTEM, "out of memory");
			l->v = v, l->cap = cap;
		}
		int page = -1;
		if (o->page.chapter >= 0)
			page = fz_page_number_from_location(ctx, doc, o->page);
		l->v[l->n++] = (ep_outline){level, page, o->y, dup(o->title ? o->title : ""), dup(o->uri)};
		walk_outline(ctx, doc, o->down, level + 1, l);
	}
}

ep_outline *ep_outline_entries(fz_context *ctx, fz_document *doc, int *n)
{
	fz_outline *o = NULL;
	outline_list l = {0};
	fz_var(o);
	fz_var(l);
	*n = 0;
	fz_try(ctx) {
		o = fz_load_outline(ctx, doc);
		walk_outline(ctx, doc, o, 0, &l);
	}
	fz_always(ctx) fz_drop_outline(ctx, o);
	fz_catch(ctx) {
		for (int i = 0; i < l.n; i++)
			free(l.v[i].title), free(l.v[i].uri);
		free(l.v);
		fail(ctx);
		return NULL;
	}
	*n = l.n;
	/* a page without text is an empty list, not a failure */
	return l.v ? l.v : calloc(1, sizeof(ep_char));
}

void ep_free_outline(ep_outline *v, int n)
{
	for (int i = 0; i < n; i++)
		free(v[i].title), free(v[i].uri);
	free(v);
}

typedef struct {
	float x0, y0, x1, y1;
	int page;
	float y;
	char *uri;
} ep_link;

/* Links of a page: an internal one has its target page (and height), an external one its URI (page -1) */
ep_link *ep_links(fz_context *ctx, fz_document *doc, int number, int *n)
{
	fz_page *page = NULL;
	fz_link *links = NULL;
	ep_link *v = NULL;
	int count = 0;
	fz_var(page);
	fz_var(links);
	fz_var(v);
	fz_var(count);
	*n = 0;
	fz_try(ctx) {
		page = fz_load_page(ctx, doc, number);
		links = fz_load_links(ctx, page);
		for (fz_link *k = links; k; k = k->next)
			count++;
		v = calloc(count ? count : 1, sizeof *v);
		if (!v)
			fz_throw(ctx, FZ_ERROR_SYSTEM, "out of memory");
		int i = 0;
		for (fz_link *k = links; k; k = k->next, i++) {
			v[i] = (ep_link){k->rect.x0, k->rect.y0, k->rect.x1, k->rect.y1, -1, 0, NULL};
			if (!k->uri)
				continue;
			if (fz_is_external_link(ctx, k->uri)) {
				v[i].uri = dup(k->uri);
			} else {
				float x = 0, y = 0;
				fz_location loc = fz_resolve_link(ctx, doc, k->uri, &x, &y);
				if (loc.chapter >= 0)
					v[i].page = fz_page_number_from_location(ctx, doc, loc);
				v[i].y = y;
			}
		}
	}
	fz_always(ctx) {
		fz_drop_link(ctx, links);
		fz_drop_page(ctx, page);
	}
	fz_catch(ctx) {
		if (v)
			for (int i = 0; i < count; i++)
				free(v[i].uri);
		free(v);
		fail(ctx);
		return NULL;
	}
	*n = count;
	return v;
}

void ep_free_links(ep_link *v, int n)
{
	for (int i = 0; i < n; i++)
		free(v[i].uri);
	free(v);
}

/* ---- PDF: pages ---------------------------------------------------------------------------------------------- */

static pdf_document *as_pdf(fz_context *ctx, fz_document *doc)
{
	pdf_document *pdf = pdf_document_from_fz_document(ctx, doc);
	if (!pdf)
		fz_throw(ctx, FZ_ERROR_ARGUMENT, "not a PDF document");
	return pdf;
}

/* Turns a page by `delta` degrees (a multiple of 90) by changing its /Rotate */
int ep_pdf_rotate(fz_context *ctx, fz_document *doc, int number, int delta)
{
	fz_try(ctx) {
		pdf_document *pdf = as_pdf(ctx, doc);
		pdf_obj *page = pdf_lookup_page_obj(ctx, pdf, number);
		int rotate = pdf_to_int(ctx, pdf_dict_get_inheritable(ctx, page, PDF_NAME(Rotate)));
		rotate = ((rotate + delta) % 360 + 360) % 360;
		pdf_dict_put_int(ctx, page, PDF_NAME(Rotate), rotate);
	}
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

int ep_pdf_delete(fz_context *ctx, fz_document *doc, int number)
{
	fz_try(ctx) pdf_delete_page(ctx, as_pdf(ctx, doc), number);
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

/* Keeps the pages listed, in that order (a page may come twice) */
int ep_pdf_rearrange(fz_context *ctx, fz_document *doc, int count, const int *pages)
{
	fz_try(ctx) pdf_rearrange_pages(ctx, as_pdf(ctx, doc), count, pages, PDF_CLEAN_STRUCTURE_DROP);
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

/* Copies page `from` of `src` (a PDF) into `dst` at position `to` (-1: at the end) */
int ep_pdf_graft(fz_context *ctx, fz_document *dst, int to, fz_document *src, int from)
{
	fz_try(ctx) pdf_graft_page(ctx, as_pdf(ctx, dst), to, as_pdf(ctx, src), from);
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

/* Copies page `from` of any document into the PDF `dst` at `to` (-1: the end), redrawn as PDF content (an image, an EPUB
 * page): the way a picture becomes a page */
int ep_pdf_add_rendered(fz_context *ctx, fz_document *dst, int to, fz_document *src, int from)
{
	fz_page *page = NULL;
	fz_device *dev = NULL;
	fz_buffer *contents = NULL;
	pdf_obj *resources = NULL, *obj = NULL;
	fz_var(page);
	fz_var(dev);
	fz_var(contents);
	fz_var(resources);
	fz_var(obj);
	fz_try(ctx) {
		pdf_document *pdf = as_pdf(ctx, dst);
		page = fz_load_page(ctx, src, from);
		fz_rect box = fz_bound_page(ctx, page);
		box = fz_translate_rect(box, -box.x0, -box.y0);
		dev = pdf_page_write(ctx, pdf, box, &resources, &contents);
		fz_run_page(ctx, page, dev, fz_identity, NULL);
		fz_close_device(ctx, dev);
		obj = pdf_add_page(ctx, pdf, box, 0, resources, contents);
		pdf_insert_page(ctx, pdf, to, obj);
	}
	fz_always(ctx) {
		fz_drop_device(ctx, dev);
		fz_drop_buffer(ctx, contents);
		pdf_drop_obj(ctx, resources);
		pdf_drop_obj(ctx, obj);
		fz_drop_page(ctx, page);
	}
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

int ep_pdf_unsaved(fz_context *ctx, fz_document *doc)
{
	pdf_document *pdf = pdf_document_from_fz_document(ctx, doc);
	return pdf ? pdf_has_unsaved_changes(ctx, pdf) : 0;
}

/* Writes the PDF to `path` (a new file: the caller swaps it in place). `clean`: garbage collection and compression, as a
 * reduction; `strip`: no document information nor XMP metadata */
int ep_pdf_save(fz_context *ctx, fz_document *doc, const char *path, int clean, int strip)
{
	fz_try(ctx) {
		pdf_document *pdf = as_pdf(ctx, doc);
		if (strip) {
			pdf_obj *trailer = pdf_trailer(ctx, pdf);
			pdf_dict_del(ctx, trailer, PDF_NAME(Info));
			pdf_obj *root = pdf_dict_get(ctx, trailer, PDF_NAME(Root));
			if (root)
				pdf_dict_del(ctx, root, PDF_NAME(Metadata));
		}
		pdf_write_options opts = pdf_default_write_options;
		opts.do_garbage = clean ? 3 : 1;
		opts.do_compress = 1;
		opts.do_compress_images = clean;
		opts.do_compress_fonts = clean;
		opts.do_use_objstms = clean;
		pdf_save_document(ctx, pdf, path, &opts);
	}
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

/* Writes the PDF as it is now (edits included) without its encryption, for "Reduce File Size": the reduction works on
 * that copy in a context of its own, away from the worker that renders the pages */
int ep_pdf_save_plain(fz_context *ctx, fz_document *doc, const char *path)
{
	fz_try(ctx) {
		pdf_document *pdf = as_pdf(ctx, doc);
		pdf_write_options opts = pdf_default_write_options;
		opts.do_garbage = 1;
		opts.do_compress = 1;
		opts.do_encrypt = PDF_ENCRYPT_NONE;
		pdf_save_document(ctx, pdf, path, &opts);
	}
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

/* One step of "Reduce File Size": opens the PDF `src`, and with `dpi` > 0 brings its pictures down to `dpi` (those above 1.5x
 * that) recompressed as JPEG at `quality` (pictures stored losslessly too when `lossy_all`), subsets its fonts, then writes
 * it to `dest` with every object compressed and the unused ones dropped. `dpi` 0: only the lossless clean-up. */
int ep_pdf_reduce(fz_context *ctx, const char *src, const char *dest, int dpi, int quality, int lossy_all)
{
	pdf_document *pdf = NULL;
	fz_var(pdf);
	fz_try(ctx) {
		pdf = pdf_open_document(ctx, src);
		if (dpi > 0) {
			char q[16];
			fz_snprintf(q, sizeof q, "%d", quality);
			pdf_image_rewriter_options io;
			memset(&io, 0, sizeof io);
			io.color_lossless_image_subsample_method = FZ_SUBSAMPLE_BICUBIC;
			io.color_lossy_image_subsample_method = FZ_SUBSAMPLE_BICUBIC;
			io.gray_lossless_image_subsample_method = FZ_SUBSAMPLE_BICUBIC;
			io.gray_lossy_image_subsample_method = FZ_SUBSAMPLE_BICUBIC;
			io.color_lossless_image_subsample_threshold = io.color_lossy_image_subsample_threshold = dpi * 3 / 2;
			io.gray_lossless_image_subsample_threshold = io.gray_lossy_image_subsample_threshold = dpi * 3 / 2;
			io.color_lossless_image_subsample_to = io.color_lossy_image_subsample_to = dpi;
			io.gray_lossless_image_subsample_to = io.gray_lossy_image_subsample_to = dpi;
			io.color_lossy_image_recompress_method = io.gray_lossy_image_recompress_method = FZ_RECOMPRESS_JPEG;
			io.color_lossy_image_recompress_quality = io.gray_lossy_image_recompress_quality = q;
			io.color_lossless_image_recompress_method = io.gray_lossless_image_recompress_method =
				lossy_all ? FZ_RECOMPRESS_JPEG : FZ_RECOMPRESS_SAME;
			if (lossy_all)
				io.color_lossless_image_recompress_quality = io.gray_lossless_image_recompress_quality = q;
			io.bitonal_image_recompress_method = FZ_RECOMPRESS_NEVER;
			io.recompress_when = FZ_RECOMPRESS_WHEN_SMALLER;
			pdf_rewrite_images(ctx, pdf, &io);
			pdf_subset_fonts(ctx, pdf, 0, NULL);
		}
		pdf_write_options opts = pdf_default_write_options;
		opts.do_garbage = 3;
		opts.do_compress = 1;
		opts.do_compress_images = 1;
		opts.do_compress_fonts = 1;
		opts.do_use_objstms = 1;
		pdf_save_document(ctx, pdf, dest, &opts);
	}
	fz_always(ctx) {
		pdf_drop_document(ctx, pdf);
	}
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

/* Any document to a PDF file, page by page (print an image, export as PDF) */
int ep_write_pdf(fz_context *ctx, fz_document *doc, const char *path)
{
	fz_document_writer *wri = NULL;
	fz_page *page = NULL;
	fz_var(wri);
	fz_var(page);
	fz_try(ctx) {
		wri = fz_new_document_writer(ctx, path, "pdf", "compress");
		int n = fz_count_pages(ctx, doc);
		for (int i = 0; i < n; i++) {
			page = fz_load_page(ctx, doc, i);
			fz_rect box = fz_bound_page(ctx, page);
			fz_device *dev = fz_begin_page(ctx, wri, box);
			fz_run_page(ctx, page, dev, fz_identity, NULL);
			fz_end_page(ctx, wri);
			fz_drop_page(ctx, page);
			page = NULL;
		}
		fz_close_document_writer(ctx, wri);
	}
	fz_always(ctx) {
		fz_drop_page(ctx, page);
		fz_drop_document_writer(ctx, wri);
	}
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

/* ---- PDF: annotations ---------------------------------------------------------------------------------------- */

/* Kinds of annotation the Markup bar makes (the order matches src/doc/mod.rs, AnnotKind) */
static enum pdf_annot_type annot_type(int kind)
{
	static const enum pdf_annot_type types[] = {PDF_ANNOT_HIGHLIGHT, PDF_ANNOT_UNDERLINE, PDF_ANNOT_STRIKE_OUT, PDF_ANNOT_INK,
		PDF_ANNOT_SQUARE, PDF_ANNOT_CIRCLE, PDF_ANNOT_LINE, PDF_ANNOT_FREE_TEXT, PDF_ANNOT_TEXT, PDF_ANNOT_REDACT, PDF_ANNOT_LINE};
	return kind >= 0 && kind < (int)(sizeof types / sizeof *types) ? types[kind] : PDF_ANNOT_UNKNOWN;
}

/* The rectangle of the i-th pair of corners in a list of points */
static fz_rect pair_rect(const float *pts, int i)
{
	return fz_make_rect(fz_min(pts[4 * i], pts[4 * i + 2]), fz_min(pts[4 * i + 1], pts[4 * i + 3]), fz_max(pts[4 * i], pts[4 * i + 2]),
		fz_max(pts[4 * i + 1], pts[4 * i + 3]));
}

/* Adds an annotation to a page. `pts` holds `n` points (x, y pairs in points of the unrotated page):
 * - highlight, underline, strike, redact: rectangles, two corners each (n even);
 * - ink: strokes separated by a NaN point;
 * - square, circle, free text: the two corners of the box; line: its two ends; note: its corner.
 * `rgb` is the colour, `width` the line width, `text` the contents (free text, note), `size` its font size, `font` one of the
 * base fonts a PDF reader has (Helv, TiRo, Cour; NULL or empty: Helv), `align` its alignment (0 left, 1 centre, 2 right). Returns the
 * index of the new annotation on the page, -1 on failure. */
int ep_annot_add(fz_context *ctx, fz_document *doc, int number, int kind, const float *pts, int n, const float *rgb,
	float opacity, float width, const char *text, float size, const char *font, int align)
{
	pdf_page *page = NULL;
	pdf_annot *annot = NULL;
	fz_point *stroke = NULL;
	fz_quad *quads = NULL;
	int index = -1;
	fz_var(page);
	fz_var(annot);
	fz_var(stroke);
	fz_var(quads);
	fz_var(index);
	fz_try(ctx) {
		pdf_document *pdf = as_pdf(ctx, doc);
		enum pdf_annot_type type = annot_type(kind);
		if (type == PDF_ANNOT_UNKNOWN || n < 1)
			fz_throw(ctx, FZ_ERROR_ARGUMENT, "bad annotation");
		page = pdf_load_page(ctx, pdf, number);
		annot = pdf_create_annot(ctx, page, type);
		fz_rect box = fz_empty_rect;
		for (int i = 0; i < n; i++)
			if (pts[2 * i] == pts[2 * i])
				box = fz_include_point_in_rect(box, fz_make_point(pts[2 * i], pts[2 * i + 1]));
		switch (type) {
		case PDF_ANNOT_HIGHLIGHT:
		case PDF_ANNOT_UNDERLINE:
		case PDF_ANNOT_STRIKE_OUT:
		case PDF_ANNOT_REDACT: {
			int count = n / 2;
			quads = malloc(count * sizeof *quads);
			if (!quads)
				fz_throw(ctx, FZ_ERROR_SYSTEM, "out of memory");
			for (int i = 0; i < count; i++)
				quads[i] = fz_quad_from_rect(pair_rect(pts, i));
			if (type == PDF_ANNOT_REDACT)
				pdf_set_annot_rect(ctx, annot, box);
			else
				pdf_set_annot_quad_points(ctx, annot, count, quads);
			break;
		}
		case PDF_ANNOT_INK: {
			stroke = malloc(n * sizeof *stroke);
			if (!stroke)
				fz_throw(ctx, FZ_ERROR_SYSTEM, "out of memory");
			int m = 0;
			for (int i = 0; i <= n; i++) {
				if (i == n || pts[2 * i] != pts[2 * i]) {
					if (m > 0)
						pdf_add_annot_ink_list(ctx, annot, m, stroke);
					m = 0;
				} else
					stroke[m++] = fz_make_point(pts[2 * i], pts[2 * i + 1]);
			}
			break;
		}
		case PDF_ANNOT_LINE:
			pdf_set_annot_line(ctx, annot, fz_make_point(pts[0], pts[1]), fz_make_point(pts[2], pts[3]));
			/* kind 10: the same line with an arrow head at its end */
			if (kind == 10)
				pdf_set_annot_line_ending_styles(ctx, annot, PDF_ANNOT_LE_NONE, PDF_ANNOT_LE_OPEN_ARROW);
			break;
		case PDF_ANNOT_TEXT:
			pdf_set_annot_rect(ctx, annot, fz_make_rect(pts[0], pts[1], pts[0] + 20, pts[1] + 20));
			break;
		default:
			pdf_set_annot_rect(ctx, annot, box);
			break;
		}
		if (type == PDF_ANNOT_FREE_TEXT) {
			pdf_set_annot_default_appearance(ctx, annot, font && *font ? font : "Helv", size > 0 ? size : 12, 3, rgb);
			pdf_set_annot_quadding(ctx, annot, align >= 0 && align <= 2 ? align : 0);
		} else if (type != PDF_ANNOT_REDACT) {
			pdf_set_annot_color(ctx, annot, 3, rgb);
		}
		if (type == PDF_ANNOT_SQUARE || type == PDF_ANNOT_CIRCLE || type == PDF_ANNOT_LINE || type == PDF_ANNOT_INK)
			pdf_set_annot_border_width(ctx, annot, width > 0 ? width : 2);
		if (type == PDF_ANNOT_FREE_TEXT)
			pdf_set_annot_border_width(ctx, annot, 0);
		if (opacity > 0 && opacity < 1)
			pdf_set_annot_opacity(ctx, annot, opacity);
		if (text && *text)
			pdf_set_annot_contents(ctx, annot, text);
		pdf_update_annot(ctx, annot);
		index = 0;
		for (pdf_annot *a = pdf_first_annot(ctx, page); a && a != annot; a = pdf_next_annot(ctx, a))
			index++;
	}
	fz_always(ctx) {
		free(stroke);
		free(quads);
		pdf_drop_annot(ctx, annot);
		fz_drop_page(ctx, (fz_page *)page);
	}
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return index;
}

typedef struct {
	int type;
	float x0, y0, x1, y1;
	char *contents;
	/* A free text: its font (Helv, TiRo, Cour...), size and colour, to edit it again */
	char font[32];
	float size;
	float rgb[3];
	int align;
} ep_annot;

/* Annotations of a page (type is MuPDF's enum pdf_annot_type), for the sidebar and to remove one */
ep_annot *ep_annots(fz_context *ctx, fz_document *doc, int number, int *n)
{
	pdf_page *page = NULL;
	ep_annot *v = NULL;
	int count = 0;
	fz_var(page);
	fz_var(v);
	fz_var(count);
	*n = 0;
	fz_try(ctx) {
		pdf_document *pdf = pdf_document_from_fz_document(ctx, doc);
		if (pdf) {
			page = pdf_load_page(ctx, pdf, number);
			for (pdf_annot *a = pdf_first_annot(ctx, page); a; a = pdf_next_annot(ctx, a))
				count++;
			v = calloc(count ? count : 1, sizeof *v);
			if (!v)
				fz_throw(ctx, FZ_ERROR_SYSTEM, "out of memory");
			int i = 0;
			for (pdf_annot *a = pdf_first_annot(ctx, page); a; a = pdf_next_annot(ctx, a), i++) {
				fz_rect r = pdf_bound_annot(ctx, a);
				v[i] = (ep_annot){pdf_annot_type(ctx, a), r.x0, r.y0, r.x1, r.y1, dup(pdf_annot_contents(ctx, a)), {0}, 0, {0, 0, 0}, 0};
				if (v[i].type == PDF_ANNOT_FREE_TEXT) {
					float c[4] = {0, 0, 0, 0};
					int n = 0;
					pdf_annot_default_appearance_unmapped(ctx, a, v[i].font, sizeof v[i].font, &v[i].size, &n, c);
					v[i].align = pdf_annot_quadding(ctx, a);
					if (n == 1)
						v[i].rgb[0] = v[i].rgb[1] = v[i].rgb[2] = c[0];
					else if (n == 3)
						v[i].rgb[0] = c[0], v[i].rgb[1] = c[1], v[i].rgb[2] = c[2];
					else if (n == 4)
						for (int k = 0; k < 3; k++)
							v[i].rgb[k] = (1 - c[k]) * (1 - c[3]);
				}
			}
		}
	}
	fz_always(ctx) fz_drop_page(ctx, (fz_page *)page);
	fz_catch(ctx) {
		if (v)
			for (int i = 0; i < count; i++)
				free(v[i].contents);
		free(v);
		fail(ctx);
		return NULL;
	}
	*n = count;
	return v;
}

void ep_free_annots(ep_annot *v, int n)
{
	for (int i = 0; i < n; i++)
		free(v[i].contents);
	free(v);
}

int ep_annot_delete(fz_context *ctx, fz_document *doc, int number, int index)
{
	pdf_page *page = NULL;
	fz_var(page);
	fz_try(ctx) {
		page = pdf_load_page(ctx, as_pdf(ctx, doc), number);
		pdf_annot *a = pdf_first_annot(ctx, page);
		for (int i = 0; a && i < index; i++)
			a = pdf_next_annot(ctx, a);
		if (!a)
			fz_throw(ctx, FZ_ERROR_ARGUMENT, "no such annotation");
		pdf_delete_annot(ctx, page, a);
	}
	fz_always(ctx) fz_drop_page(ctx, (fz_page *)page);
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

/* Applies the redaction boxes of a page: the text, images and drawings under them are removed from the file, not hidden */
int ep_apply_redactions(fz_context *ctx, fz_document *doc, int number)
{
	pdf_page *page = NULL;
	fz_var(page);
	fz_try(ctx) {
		page = pdf_load_page(ctx, as_pdf(ctx, doc), number);
		pdf_redact_options opts = {0};
		opts.black_boxes = 1;
		opts.image_method = PDF_REDACT_IMAGE_PIXELS;
		opts.line_art = PDF_REDACT_LINE_ART_REMOVE_IF_TOUCHED;
		opts.text = PDF_REDACT_TEXT_REMOVE;
		pdf_redact_page(ctx, page->doc, page, &opts);
	}
	fz_always(ctx) fz_drop_page(ctx, (fz_page *)page);
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

/* ---- PDF: forms ---------------------------------------------------------------------------------------------- */

typedef struct {
	int kind; /* MuPDF's enum pdf_widget_type: 1 button, 2 checkbox, 3 combobox, 4 listbox, 5 radio, 6 signature, 7 text */
	float x0, y0, x1, y1;
	char *name;
	char *value;
	char *options; /* choices of a list, separated by newlines */
} ep_widget;

ep_widget *ep_widgets(fz_context *ctx, fz_document *doc, int number, int *n)
{
	pdf_page *page = NULL;
	ep_widget *v = NULL;
	int count = 0;
	fz_var(page);
	fz_var(v);
	fz_var(count);
	*n = 0;
	fz_try(ctx) {
		pdf_document *pdf = pdf_document_from_fz_document(ctx, doc);
		if (pdf) {
			page = pdf_load_page(ctx, pdf, number);
			for (pdf_annot *w = pdf_first_widget(ctx, page); w; w = pdf_next_widget(ctx, w))
				count++;
			v = calloc(count ? count : 1, sizeof *v);
			if (!v)
				fz_throw(ctx, FZ_ERROR_SYSTEM, "out of memory");
			int i = 0;
			for (pdf_annot *w = pdf_first_widget(ctx, page); w; w = pdf_next_widget(ctx, w), i++) {
				fz_rect r = pdf_bound_widget(ctx, w);
				pdf_obj *field = pdf_annot_obj(ctx, w);
				char *options = NULL;
				int kind = pdf_widget_type(ctx, w);
				if (kind == PDF_WIDGET_TYPE_COMBOBOX || kind == PDF_WIDGET_TYPE_LISTBOX) {
					int k = pdf_choice_field_option_count(ctx, field);
					size_t len = 1;
					for (int j = 0; j < k; j++)
						len += strlen(pdf_choice_field_option(ctx, field, 0, j)) + 1;
					options = calloc(len, 1);
					for (int j = 0; options && j < k; j++) {
						if (j)
							strcat(options, "\n");
						strcat(options, pdf_choice_field_option(ctx, field, 0, j));
					}
				}
				v[i] = (ep_widget){kind, r.x0, r.y0, r.x1, r.y1, dup(pdf_field_label(ctx, field)),
					dup(pdf_field_value(ctx, field)), options};
			}
		}
	}
	fz_always(ctx) fz_drop_page(ctx, (fz_page *)page);
	fz_catch(ctx) {
		if (v)
			for (int i = 0; i < count; i++)
				free(v[i].name), free(v[i].value), free(v[i].options);
		free(v);
		fail(ctx);
		return NULL;
	}
	*n = count;
	return v;
}

void ep_free_widgets(ep_widget *v, int n)
{
	for (int i = 0; i < n; i++)
		free(v[i].name), free(v[i].value), free(v[i].options);
	free(v);
}

/* Sets the value of a field (text, choice) or toggles a check box / radio button (value NULL) */
int ep_widget_set(fz_context *ctx, fz_document *doc, int number, int index, const char *value)
{
	pdf_page *page = NULL;
	fz_var(page);
	fz_try(ctx) {
		page = pdf_load_page(ctx, as_pdf(ctx, doc), number);
		pdf_annot *w = pdf_first_widget(ctx, page);
		for (int i = 0; w && i < index; i++)
			w = pdf_next_widget(ctx, w);
		if (!w)
			fz_throw(ctx, FZ_ERROR_ARGUMENT, "no such field");
		int kind = pdf_widget_type(ctx, w);
		if (kind == PDF_WIDGET_TYPE_CHECKBOX || kind == PDF_WIDGET_TYPE_RADIOBUTTON || !value)
			pdf_toggle_widget(ctx, w);
		else if (kind == PDF_WIDGET_TYPE_TEXT)
			pdf_set_text_field_value(ctx, w, value);
		else if (kind == PDF_WIDGET_TYPE_COMBOBOX || kind == PDF_WIDGET_TYPE_LISTBOX)
			pdf_set_choice_field_value(ctx, w, value);
		else
			fz_throw(ctx, FZ_ERROR_ARGUMENT, "this field cannot be filled");
		pdf_update_page(ctx, page);
	}
	fz_always(ctx) fz_drop_page(ctx, (fz_page *)page);
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

/* ---- PDF: undo journal ---------------------------------------------------------------------------------------- */

/* Every edit of Épreuve runs between ep_pdf_begin and ep_pdf_end (or ep_pdf_abandon when it failed): MuPDF's journal then
 * undoes and redoes it as one step */
int ep_pdf_begin(fz_context *ctx, fz_document *doc, const char *label)
{
	fz_try(ctx) {
		pdf_document *pdf = as_pdf(ctx, doc);
		if (!pdf->journal)
			pdf_enable_journal(ctx, pdf);
		pdf_begin_operation(ctx, pdf, label);
	}
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}

void ep_pdf_end(fz_context *ctx, fz_document *doc, int ok)
{
	fz_try(ctx) {
		pdf_document *pdf = as_pdf(ctx, doc);
		if (ok)
			pdf_end_operation(ctx, pdf);
		else
			pdf_abandon_operation(ctx, pdf);
	}
	fz_catch(ctx) fail(ctx);
}

/* 1: something to undo (redo: something to redo), 0 nothing, -1 error */
int ep_pdf_can(fz_context *ctx, fz_document *doc, int redo)
{
	int r = -1;
	fz_var(r);
	fz_try(ctx) {
		pdf_document *pdf = as_pdf(ctx, doc);
		r = !pdf->journal ? 0 : redo ? pdf_can_redo(ctx, pdf) : pdf_can_undo(ctx, pdf);
	}
	fz_catch(ctx) fail(ctx);
	return r;
}

/* Position in the undo journal (the number of steps done), -1 on error: tells whether anything was done since */
int ep_pdf_journal_pos(fz_context *ctx, fz_document *doc)
{
	int pos = -1;
	fz_var(pos);
	fz_try(ctx) {
		int steps = 0;
		pdf_document *pdf = as_pdf(ctx, doc);
		pos = pdf->journal ? pdf_undoredo_state(ctx, pdf, &steps) : 0;
	}
	fz_catch(ctx) fail(ctx);
	return pos;
}

int ep_pdf_step(fz_context *ctx, fz_document *doc, int redo)
{
	fz_try(ctx) {
		pdf_document *pdf = as_pdf(ctx, doc);
		if (redo)
			pdf_redo(ctx, pdf);
		else
			pdf_undo(ctx, pdf);
	}
	fz_catch(ctx) {
		fail(ctx);
		return -1;
	}
	return 0;
}
