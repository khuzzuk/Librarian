Sprawdzić przykłady numeracji, okładki, mapy i ręcznego parowania, przywracanie z SQLite oraz przewijanie i zaznaczanie tekstu w rendererze. Decyzja: [ADR-0033](../../../../adr/0033-widok-ksiazki.md).
KA-01–03 — Testy geometrii, przewracania gestem, zaznaczenia tekstu, okładki, mapy, stron bez numeracji i odtworzenia korekt z SQLite zakończone poprawnie. Rzeczywisty 0004.pdf: 211 stron, 104 pełne pary, kolejność wszystkich stron zachowana.

Sprawdzić otwarcie i renderowanie rzeczywistego pliku 0068.pdf.
Odbiór — opens_and_renders_supplied_pdf przeszedł na 0068.pdf (374 strony). Sprawdzono indeks stron oraz wyrenderowano pierwszą stronę.

- [x] KA-04 — Czytnik odbiera bitmapę PPM niezależnie od analizy dokumentu i przechowuje tekstury bieżącego oraz dwóch sąsiednich widoków. Test `preview_and_cached_turns_before_text_is_ready` sprawdził obraz w klatce egui przy wstrzymanej analizie tekstu i identyczność tekstur przy przejściu dalej oraz wstecz.

Próba wydaniowa na 374-stronicowym 0068.pdf dała 194 ms do pierwszej tekstury, przed ukończeniem analizy tekstu. Powrót użył tej samej tekstury w pamięci. Pomiar obejmuje kod czytnika do udostępnienia tekstury, bez czasu prezentacji klatki przez system. Powtórzenie z katalogu projektu Cargo: ustaw `LIBRARIAN_TEST_PDF` i wykonaj `cargo test --release time_first_image_and_cached_return -- --ignored --nocapture`. Przeszły również `cargo fmt --check` i `cargo test` (114 zaliczonych, 7 pominiętych).
