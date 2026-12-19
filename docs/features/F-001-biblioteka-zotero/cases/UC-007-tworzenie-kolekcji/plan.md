# Plan — UC-007 Utworzenie kolekcji

[Specyfikacja](spec.md) · [Synchronizacja z kontem](../../../../adr/0003-synchronizacja.md)

- [ ] Udostępnić operację w drzewie biblioteki.
- [ ] Powiązać zapis zmiany z eksportem na konto.
- [ ] KA-01 — Utworzyć kolekcję „Projekt”, a w niej „Źródła”. Po każdym zapisie sprawdzić nazwę i ścieżkę w programie i na koncie testowym.

Wyniki prób zapisano poniżej.

## Weryfikacja implementacji

Test `collections::tests::retry_after_lost_create_ack_reads_back_same_collection` potwierdza pojedynczą kolekcję na symulowanym koncie po zgubieniu odpowiedzi. Uruchomienie z katalogu projektu Cargo: `cargo test collections::tests::retry_after_lost_create_ack_reads_back_same_collection`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.

Układ akcji sprawdzono w implementacji grupy przycisków i w pełnym zestawie testów. Wynik pomiaru wspólnego rozmiaru oraz zakres odbioru okna Windows opisuje [plan funkcji](../../plan.md).

Sprawdzić KA-02 z menu kontekstowego wiersza drzewa.

Test interfejsu selected_publication_reveals_memberships_and_child_menu_uses_clicked_parent potwierdził otwarcie menu na podkolekcji, pełną ścieżkę rodzica w formularzu i zachowanie zaznaczenia po anulowaniu. Menu i pasek narzędzi otwierają ten sam formularz przez CollectionEditor::begin_create. Test menu kończy się anulowaniem.
