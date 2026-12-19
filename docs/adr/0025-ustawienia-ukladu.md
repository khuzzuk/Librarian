# ADR-0025 — Ustawienia układu okna

Status — przyjęty, 2026-12-04

Właściciel chce przenosić układ między uruchomieniami i zachować proporcje po zmianie rozmiaru okna. Rozważono ustawienia w SQLite oraz plik tekstowy. Przyjmujemy osobny plik JSON, zgodnie z oczekiwaniem właściciela. Biblioteka i tryb demonstracyjny korzystają z tych samych preferencji użytkownika.

Plik `%LOCALAPPDATA%\Librarian\Szkic\settings.json` zawiera rozmiar zwykłego okna w punktach logicznych, stan maksymalizacji i procent szerokości okna przypisany obu panelom. Pierwsze uruchomienie i uszkodzony plik korzystają z wartości domyślnych. Zapis podmienia cały plik po zmianie układu. [Plan przeglądania biblioteki](../features/F-001-biblioteka-zotero/cases/UC-002-przegladanie/plan.md)
