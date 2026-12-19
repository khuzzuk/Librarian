# ADR-0046 — Import wydań z WorldCat

Kolejność katalogów zastąpiona przez [ADR-0048](0048-pierwszenstwo-bn.md).

Status — zastąpiony przez [ADR-0050](0050-usuniecie-api-worldcat.md).

Publiczna wyszukiwarka umożliwia przejście do katalogu. Do importu wybieramy [WorldCat Metadata API](https://developer.api.oclc.org/wc-metadata-v2), które udostępnia opis skrócony przez `search/brief-bibs`. Integracja rozszerza [wspólny moduł wyszukiwania wydań](0040-wyszukiwanie-wydan-isbn.md).

Librarian czyta identyfikator WSKey ze zmiennej środowiskowej użytkownika `OCLC_CLIENT_ID` i sekret z `OCLC_CLIENT_SECRET`. Po zmianie zmiennych trzeba ponownie uruchomić program. Token OAuth jest pobierany dla zapytania. Poświadczenia nie trafiają do bazy ani do zapytań wyszukiwarki.

Inspektor umożliwia jawne pobranie danych książki, gdy zapisano ISBN. W szkicu i importerze włączenie poświadczeń nadaje WorldCat pierwszeństwo, a nieudana próba pozostawia dostęp do pozostałych katalogów. Rekord musi mieć typ książki, tytuł i zgodny ISBN. Wyniki służą do wyboru wydania przed zapisem.
