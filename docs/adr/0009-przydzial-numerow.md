# ADR-0009 — Przydział numerów nowym opisom

Status — przyjęty  
Data — 2026-12-03

## Kontekst i decyzja

Numer publikacji wiąże opis z lokalnymi materiałami według [ADR-0007](0007-numer-katalogowy.md). Użytkownik wybrał kontynuację numeracji ponad najwyższy numer opisu. Wcześniejsze luki pozostają wolne. Program uwzględnia zajętość numerów przez rozpoznane materiały w katalogu głównym i zgłasza materiał bez opisu jako błąd.

## Konsekwencje

Przydział numeru wymaga uwzględnienia zarówno opisów, jak i nazw materiałów. Formularz pokazuje automatycznie nadaną wartość tylko do odczytu przed pierwszym zapisem. Po zgłoszeniu zajętego numeru zwykły formularz przechodzi do kolejnego wolnego. Formularz otwarty dla materiału bez opisu wykorzystuje jego istniejący numer. [Plan tworzenia ze zgłoszenia](../features/F-002-czytnik-pdf/cases/UC-006-opis-dla-materialu/plan.md)

[Plan tworzenia opisu](../features/F-001-biblioteka-zotero/cases/UC-017-nowy-opis/plan.md)
