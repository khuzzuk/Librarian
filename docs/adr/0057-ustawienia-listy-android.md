# ADR-0057 — Ustawienia listy na telefonie

Status — przyjęty na podstawie potrzeby przywrócenia kolekcji i układu listy.

Android zapisuje identyfikator kolekcji oraz zbiór kluczy pól w prywatnych preferencjach aktywności, używanych już do zapamiętania połączenia. Stan tymczasowy aktywności służy do odtworzenia widoku przez system, lecz zwykłe zamknięcie aplikacji wymaga trwałego zapisu. Zapisywanie tych preferencji na Drive wymagałoby zmian uprawnień i narzucałoby jeden widok różnym urządzeniom.

Przy otwarciu nowego indeksu aplikacja sprawdza istnienie kolekcji według ID. Nazwy pól dodatkowych pochodzą z bibliografii. Ustawienia dotyczą tego telefonu i pozostają niezależne od eksportu Windows. [Plan UC-002](../features/F-004-biblioteka-mobilna/cases/UC-002-odnajdywanie-publikacji/plan.md)
