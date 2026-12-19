# UC-001 Otwarcie trafienia — plan

[Specyfikacja](spec.md)

- [x] Powiązać każdy fragment z dokumentem i miejscem w tekście.
- [ ] KA-01 — Offline kliknąć drugie z dwóch odległych trafień na jednej stronie, następnie trafienie na innej stronie. Za każdym razem porównać widoczny tekst z wybranym fragmentem.

[Decyzja o czytniku](../../../../adr/0006-czytnik-pdf.md)

## Wynik sprawdzenia

KA-01 — `separate_occurrences_keep_exact_page_word_and_original_spelling` rozróżnił indeksy tych samych słów. `matching_word_is_visible_and_drag_copies_through_egui` sprawdził widoczność docelowego słowa w egui. Kliknięcie kolejnych wyników na rzeczywistym pulpicie pozostaje do wspólnego odbioru.
