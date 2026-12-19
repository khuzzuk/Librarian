# ADR-0048 — Pierwszeństwo Biblioteki Narodowej

Lista źródeł zastąpiona przez [ADR-0050](0050-usuniecie-api-worldcat.md).

Status — przyjęty na podstawie decyzji użytkownika. Zastępuje kolejność źródeł ustaloną w [ADR-0046](0046-worldcat.md) i [ADR-0047](0047-katalog-bn.md).

Import folderu i szkic AI kończą wyszukiwanie na pierwszym katalogu ze zgodnym wydaniem. Pierwszeństwo zależne od konfiguracji WorldCat mogło więc pominąć BN. Ustalamy stałą kolejność odpytywania: BN, opcjonalny WorldCat, K10plus, Open Library i Crossref. Przy porównywaniu wydań książki katalogi pracują równolegle, a widok umieszcza wyniki BN na początku, zachowując wybór użytkownika.
