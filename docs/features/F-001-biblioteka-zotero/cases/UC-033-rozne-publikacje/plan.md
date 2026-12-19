# UC-033 Oznaczanie różnych publikacji

[Specyfikacja](spec.md) · [Plan wykrywania par](../UC-031-mozliwe-duplikaty/plan.md)

- [ ] KA-01 — Przy trzech wzajemnie pasujących opisach A, B i C oznaczyć A i B. Po ponownym uruchomieniu i odświeżeniu sprawdzić obecność A–C oraz B–C i brak A–B.
- [ ] KA-02 — Cofnąć oznaczenie A–B i sprawdzić powrót pary. Powtórzyć po wpisaniu różnych tomów w A i B i sprawdzić, że cofnięcie nie wymusza dopasowania.

## Wynik weryfikacji z 4 grudnia 2026

`cargo test duplicates::tests::persistent_exclusions` sprawdza trwałość oznaczenia po zamknięciu i ponownym otwarciu bazy, zachowanie innej pary, powrót dopasowania po cofnięciu oznaczenia oraz brak pary po zmianie na różne tomy (KA-01 i KA-02 w bazie lokalnej).

Do wspólnego odbioru pozostaje wykonanie obu czynności z listy par oraz sprawdzenie wyniku po odświeżeniu z symulatora.

- [x] KA-03 potwierdzono w cargo test (shared_number_is_pairwise_and_reversible). [Decyzja o wspólnym materiale](../../../../adr/0026-wspolny-material.md).
