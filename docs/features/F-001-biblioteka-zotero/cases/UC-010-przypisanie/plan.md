# Plan — UC-010 Przypisanie dokumentu do kolekcji

[Specyfikacja](spec.md) · [Synchronizacja](../../../../adr/0003-synchronizacja.md)

- [ ] Użytkownik wskazuje dokument i kolekcję docelową. Program zapisuje przypisanie i uruchamia eksport na konto Zotero.
- [ ] KA-01 — Dodać dokument z kolekcji A do B, powtórzyć operację i sprawdzić w programie oraz na koncie testowym obecność tej samej pozycji po jednym razie w A i B.

Wyniki prób zapisano poniżej.

- [ ] KA-02 — Z tabeli A przeciągnąć dokument na kolekcję B w drzewie, a następnie na C. Sprawdzić tę samą publikację w A, B i C lokalnie i po eksporcie w Zotero. Powtórzyć upuszczenie na C i sprawdzić pojedyncze przypisanie.
- [ ] KA-03 — Z widoku „bez kolekcji” przeciągnąć ostatni dokument na B i sprawdzić zniknięcie elementu drzewa oraz obecność dokumentu w B.

- [ ] KA-04 — Zaznaczyć trzy dokumenty, z których jeden już należy do celu. Przeciągnąć grupę, sprawdzić poprzednie przypisania i trzy unikalne pozycje w celu po eksporcie.

## Weryfikacja implementacji

- [x] KA-05 — Test interfejsu `collection_outline_follows_drag_and_disappears_after_drop` przeciągnął opis nad kolekcję, podkolekcję i poza drzewo. Potwierdził położenie pojedynczej obwódki w rysowanej klatce, jej zniknięcie poza celem i po upuszczeniu oraz zapis do wskazanej podkolekcji dopiero po zwolnieniu przycisku.

Test `changes::tests::membership_is_idempotent_and_last_unlink_restores_unfiled` przypisuje grupę dwukrotnie i porównuje członkostwa po restarcie. Uruchomienie z katalogu projektu Cargo: `cargo test changes::tests::membership_is_idempotent_and_last_unlink_restores_unfiled`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.

- [x] KA-06 — Test collection_outline_follows_drag_and_disappears_after_drop sprawdził przezroczystość i położenie kopii tytułu oraz roku, obwódkę celu i zakończenie gestu przez upuszczenie oraz Escape.

- [x] KA-02, KA-04, KA-05 i KA-06 — W teście `collection_outline_follows_drag_and_disappears_after_drop` obwódka zmieniała cel między kolekcją i podkolekcją. Po upuszczeniu publikacji B zapisano nowe przypisanie, zachowując poprzednie. Escape i zwolnienie myszy nad inną podkolekcją zachowały przypisania B i C. Ponowne przeciągnięcie całej grupy dodało obie publikacje do tej podkolekcji. Próba przeszła przed przeniesieniem drzewa i po nim. Test `membership_is_idempotent_and_last_unlink_restores_unfiled` dodatkowo potwierdził pojedyncze członkostwo po dwukrotnym przypisaniu grupy. [ADR-0042](../../../../adr/0042-drzewo-kolekcji.md)

Próby lokalne można powtórzyć w katalogu `prototypes/biblioteka` poleceniem `cargo test --locked -- collection_outline_follows_drag_and_disappears_after_drop membership_is_idempotent_and_last_unlink_restores_unfiled`. Pełny zestaw z Popplerem i ExifTool w `PATH` zakończył się wynikiem 142 zaliczonych, 8 domyślnie pominiętych.
