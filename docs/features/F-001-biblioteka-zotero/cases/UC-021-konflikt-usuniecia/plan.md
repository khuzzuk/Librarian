# UC-021 — Rozstrzygnięcie konfliktu usunięcia z edycją

[Specyfikacja](spec.md) · [Reguły kosza](../../../../adr/0011-reguly-kosza.md)

- [ ] Powiązać operację w koszu ze stanem eksportu tej publikacji.
- [ ] KA-01 — Zmienić tytuł offline i przenieść pozycję do kosza Zotero. Po połączeniu sprawdzić, że ponowienie synchronizacji nie rozstrzyga konfliktu. Powtórzyć dla obu wyborów i porównać stan pozycji w obu bibliotekach.

- [ ] KA-02 — Zmienić offline tytuł i tagi, usunąć publikację na koncie i porównać obie pary wartości z danymi testowymi.
- [ ] KA-03 — Odłożyć wybór, zsynchronizować edycję drugiej pozycji, a następnie wrócić przez „Do poprawienia”, sprawdzić poprawkę i rozstrzygnąć konflikt.

## Weryfikacja implementacji

Test `changes::tests::ambiguous_edits_keep_both_and_deletion_requires_a_choice` sprawdza wybór wersji przy jednoczesnej edycji oraz jawną decyzję przy usunięciu. Uruchomienie z katalogu projektu Cargo: `cargo test changes::tests::ambiguous_edits_keep_both_and_deletion_requires_a_choice`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.
