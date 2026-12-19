# UC-007 — Plan kart czytnika

[Specyfikacja](spec.md) · [Wbudowany czytnik](../../../../adr/0006-czytnik-pdf.md) · [Windows 11](../../../../adr/0010-windows.md)

- [x] Udostępnić karty PDF obok biblioteki oraz zapamiętywać miejsce czytania osobno dla każdego pliku.
- [ ] KA-01 — Otworzyć dwa PDF-y, przejść do biblioteki i kolejno wrócić do obu kart.
- [ ] KA-02 — W plikach 0001.pdf i 0001a.pdf zatrzymać się przy różnych fragmentach. Zamknąć karty, uruchomić ponownie program i otworzyć każdy plik zwykłym sposobem. Porównać widoczne fragmenty z zapamiętanymi.
- [ ] KA-03 — Dla pliku z zapamiętanym miejscem otworzyć wynik wyszukiwania na innej stronie i sprawdzić, czy widoczny jest wybrany fragment.

- [x] Zapamiętać zestaw otwartych PDF-ów i wykorzystać zapisane pozycje podczas odtwarzania kart.
- [ ] KA-04 — W Windows 11 otworzyć trzy PDF-y, w każdym przejść do innego fragmentu i zamknąć jedną kartę. Uruchomić program ponownie offline i sprawdzić, że automatycznie wracają dwa pozostałe PDF-y na właściwych fragmentach.

- [ ] KA-05 — Zamknąć program z wybraną kartą PDF i sprawdzić aktywną kartę po uruchomieniu. Powtórzyć z wybraną biblioteką.
- [ ] KA-06 — Przed wznowieniem sesji przenieść ostatnio aktywny testowy PDF. Sprawdzić komunikat w jego karcie i dostępność pozostałych kart. Przywrócić plik pod pierwotną ścieżkę i ponowić otwarcie.

## Wynik sprawdzenia

KA-01–KA-05 — `closing_reopening_and_restoring_tabs_preserves_each_place` potwierdził odtwarzanie stanu w ponownie otwartym czytniku z SQLite. Test `matching_word_is_visible_and_drag_copies_through_egui` sprawdził przewinięcie do słowa. KA-06 — `unavailable_active_tab_survives_restart_with_retry` potwierdził zachowanie brakującego pliku w sesji. Próby w natywnych oknach Windows pozostają do wspólnego odbioru.
