# ADR-0015 — Okno biblioteki na Windows 11

Status — przyjęty  
Data — 2026-12-03

## Kontekst i opcje

Drzewo, tabela i panel opisu muszą działać lokalnie po utracie sieci. Rozważamy egui z eframe oraz natywne kontrolki Win32. Win32 daje standardowe zachowanie kontrolek, ale wymaga osobnego powiązania drzewa i tabeli ze stanem aplikacji.

## Decyzja i uzasadnienie

Wybieramy eframe. Pozwala zbudować trzy widoki na wspólnym stanie w Rust. Na Windows 11 Pro (kompilacja 26200) uruchomiono polskie okno pustej biblioteki, zamknięto je i dwukrotnie uruchomiono okno biblioteki wzorcowej.

## Konsekwencje i powiązania

Dystrybucja wymaga sprawnego backendu graficznego. [Etap 1](../plan-pierwszego-wydania.md) · [Przeglądanie](../features/F-001-biblioteka-zotero/cases/UC-002-przegladanie/plan.md)
