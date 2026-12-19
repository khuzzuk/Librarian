# UC-021 — Rozstrzygnięcie konfliktu usunięcia z edycją

[Intencja](intent.md)

- KA-01 — Po wykryciu takiego konfliktu podczas odświeżania lub wysyłki program zachowuje poprawkę i czeka na wybór użytkownika. Przyjęcie usunięcia przenosi opis do lokalnego kosza. Zachowanie edycji przywraca pozycję na koncie i wysyła poprawiony opis.

- KA-02 — Przed wyborem program pokazuje każde lokalnie zmienione pole wraz z wartością sprzed niewysłanych edycji i aktualną wartością lokalną.
- KA-03 — Użytkownik może odłożyć decyzję. Lokalna poprawka pozostaje dostępna w „Do poprawienia”, a synchronizacja pozostałych publikacji trwa. Po rozstrzygnięciu zgłoszenie znika.
