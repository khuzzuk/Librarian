# ADR-0058 — Kopie materiałów i pozycja lektury

Status — przyjęty na podstawie prośby właściciela o trwałe przechowywanie PDF i miejsca lektury.

Telefon przechowuje ostatni prawidłowy indeks i kompletne PDF w prywatnym katalogu aplikacji. Nazwa PDF odpowiada SHA-256, co umożliwia współdzielenie kopii przez kilka opisów i rozpoznawanie zmienionej treści. Katalog tymczasowy Androida mógłby zostać opróżniony przez system. Katalog publiczny wymagałby obsługi zewnętrznych zmian plików.

Transfer kończy się sprawdzeniem skrótu i otwarciem dokumentu przed atomowym udostępnieniem kopii. Preferencje przechowują numer strony i względne przesunięcie wewnątrz strony według wersji PDF. Jedno stuknięcie przełącza pasek czytnika i paski systemowe. [Plan UC-001](../features/F-004-biblioteka-mobilna/cases/UC-001-czytanie-na-androidzie/plan.md)
