# ADR-0011 — Synchronizacja stanu kosza

Status — przyjęty  
Data — 2026-12-03

Przywrócenie z lokalnego kosza dotyczy tej samej publikacji na koncie. Pozycja w koszu rezerwuje swój numer katalogowy przez cały pobyt w koszu.

[Reguła nowszego opisu](0004-nowsza-wersja-opisu.md) rozstrzyga dwie edycje. W przypadku usunięcia na koncie i oczekującej lokalnej poprawki rozważono wybór według czasu, pierwszeństwo usunięcia oraz decyzję użytkownika. Użytkownik wybrał rozstrzygnięcie ręczne, aby zachować kontrolę nad niewysłaną pracą. Wznowienie eksportu musi respektować oczekującą decyzję.

[Plan przywrócenia](../features/F-001-biblioteka-zotero/cases/UC-020-przywrocenie-z-kosza/plan.md) · [Plan konfliktu](../features/F-001-biblioteka-zotero/cases/UC-021-konflikt-usuniecia/plan.md)

Odłożona decyzja wstrzymuje synchronizację konfliktowej pozycji. Pozostałe publikacje synchronizują się niezależnie. Porównanie ma zachować wartości sprzed niewysłanych zmian i wartości lokalne do czasu rozstrzygnięcia.
