# ADR-0047 — Import z publicznego katalogu Biblioteki Narodowej

Status — przyjęty na podstawie potrzeby importu bez klucza instytucjonalnego.

Kolejność katalogów zastąpiona przez [ADR-0048](0048-pierwszenstwo-bn.md).

Wybieramy [BN Data](https://data.bn.org.pl/docs/bibs), z parametrem `isbnIssn` i wynikiem MARCXML. NUKAT opisuje dostęp Z39.50 jako limitowany. Serwis e-ISBN udostępnia zgłoszenia wydawców w ONIX. BN Data umożliwia wykorzystanie istniejącego mapowania MARC i dostarcza opracowane opisy bibliograficzne.

Adapter w `edition_lookup.rs` rozszerza [ADR-0040](0040-wyszukiwanie-wydan-isbn.md). Inspektor umożliwia jawne pobranie z BN. W automatycznym wyszukiwaniu BN poprzedza K10plus, a skonfigurowane WorldCat zachowuje pierwszeństwo. BN przeszukuje kilka pól MARC, dlatego aplikacja weryfikuje ISBN w 020a i poziom bibliograficzny rekordu.
