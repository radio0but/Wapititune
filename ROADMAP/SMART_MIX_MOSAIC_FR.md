# Mosaïque des mix déjà créés

Dans **Affichage → Mosaïque des mix et listes…**, la vue affiche les listes intelligentes/Genius identifiées par les métadonnées disponibles et les listes de recommandations locales déjà identifiées par Wapititune. « Toutes les listes » inclut aussi les listes ordinaires : certaines recommandations issues de l'ITL natif se présentent justement comme des listes ordinaires, sans provenance Genius persistante. Nous ne leur attribuons donc pas un marqueur fictif.

Les quatre cases utilisent les premiers groupes album/artiste distincts du résumé de la liste existante, dans l'ordre des membres. Une image absente ou identique à une image précédente reste une note neutre. Aucun calcul de recommandation, aucune requête réseau, aucune création de liste ni actualisation des règles ne se produit à l'ouverture. Le clic ouvre la liste existante via la navigation habituelle ; les occurrences répétées restent intactes.

La mosaïque défile en continu, sans pagination visible. Un seul travailleur de résumés traite des lots internes de douze listes au maximum; le cache de résumés est limité à 32 listes autour de la fenêtre visible. Les résultats obsolètes sont ignorés ou annulés; les quatre candidats de chaque liste utilisent le cache miniature existant (file plafonnée à 32, cache LRU 128). Les listes historiques et leurs médias restent en lecture seule. Le filtre « Toutes les listes » n'altère pas leur type.

Test cible : `qt-desktop/tests/smart_mix_mosaic.py`, avec 32 000 métadonnées fictives, cinq fichiers de silence, quatre pochettes générées, un mix avec répétition, douze autres listes intelligentes défilables et une liste ordinaire. À exécuter exclusivement dans une session Qt isolée, sans réseau, périphériques ni écran physique.
