# ADR-0013 — Odtworzenie stanu sprzed scalenia

Status — zastąpiony przez [ADR-0014](0014-wygasniecie-cofniecia-scalenia.md)  
Data — 2026-12-03

## Kontekst

Historia obejmuje pięć poprzednich wersji opisu. Użytkownik wymaga cofnięcia scalenia przez cały pobyt drugiej pozycji w koszu, również po kolejnych edycjach i zmianach nazw plików.

## Rozważane opcje

Odtwarzanie wyłącznie z historii traci dane po rotacji wersji. Trwały lokalny zapis operacji wymaga dodatkowego miejsca, ale pozwala powiązać dwa opisy i odwrócić konkretne zmiany nazw.

## Decyzja i uzasadnienie

Zachowujemy dla scalenia klucze obu pozycji, stan potrzebny do odtworzenia opisów, mapę dawnych i nowych ścieżek oraz postęp wykonania. Podstawą decyzji są potwierdzone wymagania dotyczące czasu dostępności cofnięcia i lokalnych wariantów plików.

## Konsekwencje i powiązania

Zapis musi przetrwać restart i umożliwiać bezpieczne ponowienie etapów. Obejmuje nazwy zasobów, bez kopiowania zawartości PDF do Zotero. Obowiązują zasady [numeracji](0007-numer-katalogowy.md) i [kosza](0011-reguly-kosza.md).

[Plan scalenia](../features/F-001-biblioteka-zotero/cases/UC-032-scalanie-opisow/plan.md) · [Plan cofnięcia](../features/F-001-biblioteka-zotero/cases/UC-034-cofniecie-scalenia/plan.md)
