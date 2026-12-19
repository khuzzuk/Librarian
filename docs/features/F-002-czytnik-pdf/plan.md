# F-002 Czytnik PDF — plan

[Specyfikacja](spec.md) · [Plan pierwszego wydania](../../plan-pierwszego-wydania.md)

- [ ] KA-02 — Zrealizować [UC-002 Dopasowanie materiałów](cases/UC-002-dopasowanie/plan.md), następnie [UC-003 Otwarcie przez system](cases/UC-003-otwarcie-systemowe/plan.md). Sprawdzić wynik z lokalnym katalogiem wzorcowym. [ADR-0007](../../adr/0007-numer-katalogowy.md)
- [x] Wybrać silnik PDF i udokumentować wybór przed implementacją.
- [ ] KA-01 — Zrealizować [UC-001 Otwarcie trafienia](cases/UC-001-otwarcie-trafienia/plan.md) i sprawdzić przejście do fragmentu offline.

[Lokalne PDF-y](../../adr/0005-lokalne-pdf.md) · [Wbudowany czytnik](../../adr/0006-czytnik-pdf.md)

- [ ] Zrealizować [UC-004 Wybór materiału publikacji](cases/UC-004-wybor-materialu/plan.md) po dopasowaniu zasobów.

- [ ] Po wdrożeniu sprawdzania numerów zrealizować [UC-005 Widok „Do poprawienia”](cases/UC-005-do-poprawienia/plan.md).

- [ ] Po udostępnieniu widoku błędów zrealizować [UC-006 Utworzenie opisu dla materiału](cases/UC-006-opis-dla-materialu/plan.md).

- [ ] KA-03 — Zrealizować [UC-007 Czytanie w kartach i wznowienie lektury](cases/UC-007-karty-i-wznawianie/plan.md) i sprawdzić oba sposoby otwierania na [Windows 11](../../adr/0010-windows.md).

- [ ] Zrealizować [UC-008 Kopiowanie tekstu](cases/UC-008-kopiowanie-tekstu/plan.md) i sprawdzić wklejenie poza czytnikiem.

- [ ] W ramach odbioru polskiego interfejsu sprawdzić polecenia czytnika i komunikat karty niedostępnego PDF-u.

## Wynik sprawdzenia

Silnik i wymagania instalacyjne opisują [ADR-0021](../../adr/0021-silnik-pdf.md) i [instrukcja czytnika](../../czytnik-pdf.md). Przeszły testy `pdf::`, `reader::`, `pdf_search::` i `materials::`. Próby aplikacji skojarzonych, rzeczywistego schowka i natywnego okna pozostają do wspólnego odbioru.

[UC-009 — Znalezienie materiału po tytule](cases/UC-009-szukanie-materialu/plan.md) obejmuje korektę powiązania na podstawie lokalnego wyszukiwania.
Widok kartkowy i rozkładówki — [UC-010](cases/UC-010-widok-ksiazki/plan.md).
