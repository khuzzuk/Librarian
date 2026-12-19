# UC-018 — Specyfikacja kosza

[Intencja](intent.md)

- KA-01 — Po usunięciu wcześniej zaimportowanej publikacji z biblioteki Zotero i udanym odświeżeniu jej lokalny opis znika z aktywnej biblioteki i pojawia się w koszu z oznaczeniem „usunięto w zotero”.
- KA-02 — Kolejne odświeżenie zachowuje jeden wpis w koszu. Operacja dotyczy opisu publikacji. Lokalne pliki pozostają na dysku.

Samo odpięcie publikacji od kolekcji pozostawia ją w bibliotece. Niepełne pobranie nie stanowi potwierdzenia usunięcia. Przy niewysłanej edycji zastosuj [wybór użytkownika](../UC-021-konflikt-usuniecia/spec.md). Przywracanie opisuje [UC-020](../UC-020-przywrocenie-z-kosza/spec.md).

- KA-03 — Po przywróceniu pozycji w Zotero i kliknięciu „Odśwież” ten sam opis wraca do aktywnej biblioteki i znika z lokalnego kosza.
