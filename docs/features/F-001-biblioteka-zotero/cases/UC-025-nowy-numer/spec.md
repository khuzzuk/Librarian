# UC-025 — Nadanie nowego numeru po konflikcie

[Intencja](intent.md)

Warunkiem jest zgłoszona kolizja numeru przy [pierwszym połączeniu konta](../UC-024-start-offline/spec.md).

- KA-01 — W „Do poprawienia” jedno polecenie nadaje lokalnej publikacji kolejny wolny numer zgodnie z regułami katalogu i wznawia jej wysyłkę. Publikacja już obecna na koncie zachowuje dotychczasowy numer.

- KA-02 — Przed zmianą numeru użytkownik wskazuje publikację, do której należy plik. Przy wyborze pozycji lokalnej program zastępuje numer w nazwie pliku nowym, zachowując sufiks i rozszerzenie. Przy wyborze pozycji z Zotero nazwa pozostaje przy dotychczasowym numerze.

- KA-03 — Gdy pod tym samym numerem pasuje kilka plików, użytkownik wybiera publikację dla każdego z nich niezależnie. Nowy numer otrzymują w nazwie tylko pliki wskazane dla lokalnej pozycji.

- KA-04 — Z listy plików konfliktu można otworzyć każdy plik przed wyborem publikacji. PDF otwiera się w czytniku programu, inny plik w skojarzonej aplikacji. Sam podgląd zachowuje numer, nazwę pliku i stan przypisania.
