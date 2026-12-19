# 0027. Opisy książek według ISBN

Przyjęta na podstawie potrzeby normalizacji i próby z ISBN 9780198269861. Pierwszeństwo ma lokalna książka. Publiczne API Crossref udostępnia metadane od wydawców, a Open Library identyfikuje wydanie po ISBN. WorldCat Search API wymaga uprawnień instytucjonalnych OCLC. Adaptery mapują odpowiedź na schemat Zotero przed zapisem. Dopasowanie wymaga zgodności ISBN i decyzji użytkownika. Powiązanie bibliograficzne to bookTitle i ISBN rozdziału.
Rozszerzenie katalogów bibliotecznych opisuje [ADR-0032](0032-k10plus.md).
