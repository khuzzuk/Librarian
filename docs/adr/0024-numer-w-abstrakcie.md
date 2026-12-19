# ADR-0024 — Numer w abstrakcie typu bez pola archiwum

Status — przyjęty, 2026-12-04

## Kontekst i decyzja

Dwanaście typów bibliograficznych w schemacie Zotero nie udostępnia pola „Miejsce w archiwum”. Rozważono pole „Extra” i początek abstraktu. Właściciel zatwierdził początek abstraktu zgodny z regułą odczytu z [ADR-0007](0007-numer-katalogowy.md).

## Konsekwencje

Nowy opis takiego typu otrzymuje cztery cyfry w `abstractNote`. Jeśli abstrakt zawiera treść, numer może zajmować osobny pierwszy wiersz. Zmiana numeru zastępuje dotychczasowe cztery cyfry i zachowuje dalszy tekst. Wybór miejsca zapisu wynika z pól dostępnych dla typu w schemacie. Pliki nadal korzystają z tej samej numeracji.

[Tworzenie opisu](../features/F-001-biblioteka-zotero/cases/UC-017-nowy-opis/plan.md)
