# Validation fournisseur Genius / ListenBrainz — 26 décembre 2026

## Ce qui a réellement été testé

Sur le moteur CLI compilé du candidat `8c2bb1c99c74e87ea147efa7a60927c54fa31d33`, dans un bac à sable Linux à HOME et configuration vierges, sans appareils ni collection personnelle. Le catalogue SQLite utilisé était une projection jetable d'un XML fabriqué; les quatre fichiers FLAC étaient des copies d'un silence synthétique, **pas les enregistrements identifiés**. Aucun fichier audio, extrait, parole, compte, jeton ou historique d'écoute n'a été envoyé ou téléchargé.

* Une recherche MusicBrainz sans `--online` est refusée (code 2). Une recommandation ordinaire sans cette option reste locale. Même avec l'option, une piste fictive sans MBID donne « Aucun appel réseau ».
* Pour la recommandation en ligne explicite, seul le MBID de l'enregistrement (UUID canonique) part vers l'origine HTTPS fixe de ListenBrainz Labs. Pas de redirection, de proxy, de fichier curlrc/netrc, de connexion utilisateur ni de scrobble. Le client envoie également les en-têtes HTTP ordinaires, dont l'identifiant public de l'application.
* Le MBID de départ est l'exemple public [Roads — Portishead, Dummy](https://labs.api.listenbrainz.org/similar-recordings?algorithm=session_based_days_7500_session_300_contribution_5_threshold_15_limit_50_skip_30_top_n_listeners_1000&recording_mbids=8a49dba0-253a-4535-b87f-78bb035336ce), publié par ListenBrainz lui-même. Réponse HTTPS analysée par le moteur : `source=listenbrainz`, 98 MBIDs non associés localement ignorés, 0 ambiguïté. Parmi les deux candidats volontairement présents dans le catalogue de test :

| Enregistrement public (métadonnées uniquement) | MBID | Score observé |
|---|---|---:|
| Teardrop — Massive Attack | f3bba4cd-8018-468b-902e-bc8f029593e5 | 350 |
| In the Waiting Line — Zero 7 | 0e6871fc-d16f-4cc8-86fc-c8d368f906d4 | 156 |

La liste obtenue est Roads (départ), puis ces deux candidats, avec le motif « ListenBrainz Labs ». Une piste absente du catalogue ne devient jamais un fichier téléchargeable. Ces scores reflètent le jeu de données collectif à l'instant du test, et ne sont ni des pourcentages ni des garanties de stabilité.
* La recherche d'identité MusicBrainz explicite (titre, artiste et album publics) a retourné le message temporairement indisponible/limitation (code 2, le moteur regroupe HTTP 429 et 503); aucun nouvel essai ni attribution automatique. **La découverte d'identité en ligne n'est donc pas validée par cet essai**, contrairement au classement live à partir d'un MBID déjà connu.
* Les cinq empreintes SHA-256 des fichiers source (XML et quatre silences) sont restées identiques. Le cache de recommandations de test peut changer; aucun ITL historique ni média réel n'a été ouvert ou modifié.

Le test live ci-dessus valide le fournisseur réel et le moteur de classement. Il ne démontre pas à lui seul le parcours complet Qt sur un ITL natif. Celui-ci possède un autre test synthétique hors réseau (`qt-desktop/tests/native_recommendation_mock.py`) couvrant les confirmations, l'association privée et la création d'une playlist native vérifiée. Aucun appareil Apple n'est concerné.

## Reproduction manuelle, sur un catalogue isolé uniquement

Ne pas lancer ceci lors des tests unitaires, ni en boucle, ni avec des métadonnées personnelles. Dans un environnement vierge privé, construire un XML synthétique comportant les trois MBIDs ci-dessus (départ 8a49dba0-253a-4535-b87f-78bb035336ce) et une piste fictive sans MBID; les `Location` doivent désigner quatre copies locales d'un silence de test, et chaque piste possède son propre Track ID (1 à 4) et Persistent ID. Utiliser `MusicBrainz Recording ID` dans les dictionnaires de pistes. Avec le binaire exact du candidat, lancer `rockdock cache-build fixture.xml test.sqlite`, puis `rockdock recommendations test.sqlite 1` (hors ligne), et `rockdock recommendations test.sqlite 4 --online` (absence d'identifiant). Vérifier les empreintes des sources.

Pour vérifier à nouveau le fournisseur **uniquement si nécessaire et si le réseau est explicitement autorisé**, exécuter une fois `rockdock recommendations test.sqlite 1 --online` dans un environnement sans accès aux fichiers/configurations privés et à un réseau limité aux services publics nécessaires. Facultativement, une seule recherche `rockdock recording-search test.sqlite 1 --online` permet de vérifier la découverte d'identité; arrêter si le fournisseur limite les requêtes ou est indisponible. Le moteur ne relance pas automatiquement. Ne pas transformer l'indisponibilité en échec de l'analyse locale; un jeu de résultats peut changer après le test.

Références : [MusicBrainz API/Search](https://musicbrainz.org/doc/MusicBrainz_API/Search), [ListenBrainz Labs Dataset Hoster](https://labs.api.listenbrainz.org/), [Similar Recordings Viewer](https://labs.api.listenbrainz.org/similar-recordings).
