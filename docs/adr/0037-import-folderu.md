# ADR-0037 — Import z osobnego folderu

Status — zastąpiony przez [ADR-0038](0038-przenoszenie-importu.md), 2026-12-06

Właściciel wymaga zatwierdzenia przed przeniesieniem PDF-u i nadania nowej sygnatury. Proste przemianowanie pliku wymaga jednego woluminu, a niezależne kopiowanie i zapisywanie rekordu utrudnia ponowienie po awarii. Wybieramy kopię roboczą na dysku docelowym i trwały wpis SQLite w tej samej transakcji co opis. Wpis pozwala dokończyć wcześniej zatwierdzone przeniesienie przy kolejnym imporcie. Folder wejściowy jest preferencją w settings.json. Poppler, ExifTool, dotychczasowe katalogi ISBN i lokalny formularz AI obsługują przygotowanie szkicu.

[Plan importu](../features/F-001-biblioteka-zotero/cases/UC-038-folder-importowy/plan.md)
