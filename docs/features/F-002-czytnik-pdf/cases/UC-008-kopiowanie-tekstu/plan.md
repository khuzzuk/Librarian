# UC-008 — Plan kopiowania

[Specyfikacja](spec.md) · [Wbudowany czytnik](../../../../adr/0006-czytnik-pdf.md)

- [x] Udostępnić zaznaczanie warstwy tekstowej i kopiowanie do schowka Windows.
- [ ] KA-01 — Skopiować zaznaczone zdanie i porównać tekst wklejony w Notatniku z oryginałem.
- [ ] KA-02 — Zamknąć i otworzyć PDF, po czym sprawdzić ten sam fragment.

## Wynik sprawdzenia

KA-01 — `matching_word_is_visible_and_drag_copies_through_egui` wysłał gest przeciągnięcia i kopiowanie do egui, następnie sprawdził tekst w wyjściu platformowym. KA-02 — sesja zapisuje stronę i przewinięcie, a zaznaczenie żyje w otwartej karcie. Wklejenie do Notatnika i oględziny karty po ponownym otwarciu pozostają do wspólnego odbioru.
