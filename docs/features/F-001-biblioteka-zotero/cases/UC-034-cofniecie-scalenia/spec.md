# UC-034 Cofnięcie scalenia

[Intencja](intent.md)

- KA-01 — Polecenie „Cofnij scalenie” jest dostępne, dopóki drugi opis znajduje się w koszu jako pozycja scalona i zachowany opis nie został później zmieniony. Trwałe usunięcie tej pozycji kończy możliwość cofnięcia.
- KA-02 — Po cofnięciu oba opisy są aktywne pod swoimi dotychczasowymi kluczami. Program odtwarza metadane, tagi, kolekcje, numery katalogowe i nazwy plików sprzed operacji, z uwzględnieniem decyzji przy kolizji z KA-04. Po synchronizacji stan obu opisów odpowiada wynikowi cofnięcia na koncie Zotero.
- KA-03 — Pierwsza zapisana edycja zachowanego opisu po scaleniu kończy możliwość cofnięcia. Restart i odświeżenie bez zmiany treści zachowują tę możliwość.
- KA-04 — Gdy dawna nazwa jest zajęta, program przed wykonaniem cofnięcia proponuje kolejny wolny wariant dla pierwotnego numeru i rozszerzenia. Czeka na wybór użytkownika. Akceptacja przywraca plik pod wybraną nazwą, zachowując zawartość zajętej ścieżki. Anulowanie pozostawia scalenie dostępne do ponownej próby.
