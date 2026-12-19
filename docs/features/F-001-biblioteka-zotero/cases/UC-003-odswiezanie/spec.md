# UC-003 — Specyfikacja odświeżania

[Intencja](intent.md)

Po [pierwszym imporcie](../UC-001-import/spec.md) użytkownik dodaje opis na koncie Zotero i wybiera „Odśwież” w programie.

- KA-01 — Nowy opis pojawia się po wybraniu „Odśwież”, wraz z polami i tagami.
- KA-02 — Kolejne odświeżenie biblioteki bez zmian zachowuje liczbę pozycji.

- KA-03 — Nowsza zmiana z konta zastępuje cały opis na dysku, łącznie z tagami. Starsza zmiana z konta pozostawia nowsze dane lokalne bez zmian.

Potwierdzone usunięcie na koncie obsługuje [UC-018 Kosz](../UC-018-kosz/spec.md).

- KA-04 — Gdy kolejności obu zmian nie da się ustalić, obie wersje pozostają dostępne do wyboru w „Do poprawienia” zgodnie z [ADR-0020](../../../../adr/0020-konflikt-kolejnosci.md).

Polecenie ręcznej synchronizacji ma postać ikony po prawej stronie opcji „Rozszerzone”. Podpowiedź wskazuje stan lub błąd, a kliknięcie rozpoczyna odświeżenie i eksport.
