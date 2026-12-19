# ADR-0012 — Pliki i numer po trwałym usunięciu opisu

Status — przyjęty  
Data — 2026-12-03

## Kontekst i decyzja

Dla usunięcia z kosza rozważano zakres lokalny lub oba kosze, pozostawienie plików w miejscu lub ich przeniesienie oraz ponowny przydział numeru lub stałą rezerwację. Użytkownik wybrał usunięcie opisu lokalnie i na koncie, przeniesienie plików do podkatalogu bin oraz bezterminową rezerwację numeru.

## Konsekwencje

Przydział numeru musi uwzględniać trwałą rezerwację niezależnie od istnienia opisu i plików. Podkatalog bin leży poza zakresem płaskiego wyszukiwania materiałów. Ponowienie przerwanej operacji musi uwzględnić już przeniesione pliki oraz stan operacji na koncie.

[Plan usuwania](../features/F-001-biblioteka-zotero/cases/UC-022-trwale-usuniecie/plan.md) · [Plan numeracji nowego opisu](../features/F-001-biblioteka-zotero/cases/UC-017-nowy-opis/plan.md)
