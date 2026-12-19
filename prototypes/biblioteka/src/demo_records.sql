-- Pełne metadane trzech przykładów umożliwiają edycję i historię także offline.
INSERT OR IGNORE INTO zotero_record(id, body)
SELECT id, json_object('key',id,'version',0,'data',json_object(
    'key',id,'version',0,'title',title,'date',year,'dateAdded',added || 'T00:00:00Z',
    'dateModified',added || 'T00:00:00Z',
    'itemType',CASE id WHEN 'A' THEN 'book' WHEN 'B' THEN 'journalArticle' ELSE 'bookSection' END,
    'creators',json_array(json_object('creatorType','author',
        'firstName',CASE id WHEN 'A' THEN 'Ewa' WHEN 'B' THEN 'Jan' ELSE 'Anna' END,
        'lastName',CASE id WHEN 'A' THEN 'Maj' WHEN 'B' THEN 'Lis' ELSE 'Kot' END)),
    'tags',json(CASE id WHEN 'A' THEN '[{"tag":"bibliografia"},{"tag":"metody"}]'
        WHEN 'B' THEN '[{"tag":"metody"}]' ELSE '[]' END),
    'collections',json((SELECT json_group_array(collection) FROM membership WHERE publication=p.id)),
    'relations',json('{}')))
FROM publication p WHERE id IN ('A','B','C');
UPDATE zotero_record SET body=json_set(body,'$.data.publisher','Oficyna Próbna','$.data.ISBN','') WHERE id='A';
UPDATE zotero_record SET body=json_set(body,'$.data.publicationTitle','Studia Przykładowe','$.data.volume','12') WHERE id='B';
UPDATE zotero_record SET body=json_set(body,'$.data.bookTitle','Porządek zbiorów') WHERE id='C';
