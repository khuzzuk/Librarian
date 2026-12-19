# ADR-0021 — Poppler dla lokalnych PDF-ów

Status — przyjęty, 2026-12-04

## Kontekst

[ADR-0006](0006-czytnik-pdf.md) wymaga czytnika w oknie Librariana. Wyszukiwanie i kopiowanie potrzebują tekstu w kolejności czytania oraz położenia każdego słowa na widocznej stronie.

## Rozważane opcje

PDFium wymaga dystrybucji biblioteki natywnej i powiązań Rust. Osadzenie przeglądarki wykorzystałoby gotowe kontrolki, ale wymaga integracji z jej stanem zaznaczenia i przewijania. Poppler osobno dostarcza obraz strony, granice słów i metadane obrotu. Wszystkie trzy narzędzia są dostępne w środowisku testowym Windows.

## Decyzja i uzasadnienie

Wybieramy Poppler. W próbie bez użycia pulpitu lokalny PDF z dwoma wystąpieniami „Ala” dał bitmapę PNG i dwie różne ramki tekstu. W drugiej próbie dokument miał obrót 90° i mniejszy CropBox. Ramki z pdftotext uwzględniały obrót, a wymiary podane przez pdftotext odpowiadały stronie przed obrotem. Moduł koryguje wymiary na podstawie wartości z pdfinfo, dzięki czemu czytnik może wyróżniać słowa na obrazie w jednym układzie współrzędnych.

## Konsekwencje i powiązania

Test Rust `offline_words_select_copy_and_render_at_distinct_positions` utworzył lokalny dwustronicowy PDF i wyrenderował obie strony. Dla każdej strony sprawdził proporcje obrazu, obecność ciemnych pikseli znaków we właściwych ramkach, dwa odrębne położenia tego samego słowa i odczyt zaznaczenia „Ala druga” w kierunku wstecznym. Próba przeszła na Windows z zestawem Poppler 25.07.0 dostępnym w PATH.

Do działania potrzebna jest instalacja Popplera z pdftotext, pdfinfo i pdftoppm. Katalog zawierający te programy należy dodać do PATH. Na Windows narzędzia uruchamiają się bez okna konsoli. Pliki PDF pozostają na dysku. Wyodrębnienie warstwy tekstowej działa offline, a skan strony może dać pustą listę słów. Renderowanie na żądanie dostarcza jedną stronę o dłuższej krawędzi do 1600 pikseli. Odbiór przewijania do trafienia i kopiowania do schowka w oknie Windows wymaga wspólnego terminu z użytkownikiem.

[Plan czytnika](../features/F-002-czytnik-pdf/plan.md) · [Otwarcie trafienia](../features/F-002-czytnik-pdf/cases/UC-001-otwarcie-trafienia/plan.md) · [Kopiowanie](../features/F-002-czytnik-pdf/cases/UC-008-kopiowanie-tekstu/plan.md) · [Wyszukiwanie](../features/F-001-biblioteka-zotero/cases/UC-015-wyszukiwanie/plan.md)
