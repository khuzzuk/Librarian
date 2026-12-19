# ADR-0038 — Przenoszenie zatwierdzonego PDF-u zależnie od woluminu

Status — przyjęty na podstawie wymagania właściciela, 2026-12-06. Zastępuje [ADR-0037](0037-import-folderu.md).

Na wspólnym woluminie program przenosi oryginalny plik przez zmianę nazwy. Zachowuje to jego tożsamość i eliminuje koszt kopiowania. Między woluminami nadal używa pliku roboczego w katalogu materiałów i usuwa zweryfikowane źródło po opublikowaniu celu. Samo przemianowanie między woluminami nie jest dostępne. W obu wariantach dziennik SQLite jest zatwierdzany razem z opisem i umożliwia wznowienie. Wcześniejsze zadania z kopią roboczą zachowują swój przebieg. Folder wejściowy pozostaje preferencją w settings.json.

[Plan importu](../features/F-001-biblioteka-zotero/cases/UC-038-folder-importowy/plan.md)
