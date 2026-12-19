# ADR-0036 — Zapis metadanych PDF w wersji przenośnej

Status — zastąpiony przez [ADR-0045](0045-pelny-opis-pdf.md).

Właściciel wybrał zapis do powiązanego pliku po podglądzie oraz ręczną decyzję między opisem tekstu i książki. Poppler służy do odczytu. Do edycji rozważono serializację dokumentu biblioteką Rust oraz dołączenie ExifTool do Runtime. Wybieramy ExifTool ze względu na obsługę słownika Info i istniejącego XMP oraz możliwość aktualizacji pojedynczych pól. Narzędzie pracuje lokalnie na kopii w katalogu pliku. Zastąpienie oryginału następuje po weryfikacji. Wydanie Windows wymaga katalogu Runtime/ExifTool z programem i jego bibliotekami.

[Plan zapisu opisu do PDF](../features/F-001-biblioteka-zotero/cases/UC-037-metadane-pdf/plan.md)
