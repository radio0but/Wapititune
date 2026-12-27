# Défilement continu des morceaux

Dans les vues de morceaux (y compris une grande liste de lecture), le
ListView Qt utilise le nombre réel d'occurrences filtrées comme modèle
numérique à partir de 101 lignes. Il ne reçoit pas un tableau de 40 000
objets et ne crée que les délégués nécessaires à l'écran et au cache visuel.
La requête Rust ne livre que des fenêtres de 100 métadonnées ; le viewport
et les fenêtres voisines sont préchargés et les anciennes fenêtres évincées.
La barre de défilement représente la totalité du résultat ; les boutons
de page disparaissent des vues de morceaux. Les grilles albums/artistes,
les détails artistes et certaines colonnes de navigation restent paginés.

L'identité de sélection utilise le Track ID et, pour une liste, la position
de l'occurrence : B–A–B ne devient pas B–A. Une sélection persiste quand
sa fenêtre sort de l'écran. Home/End, Ctrl+Home/End, déplacement,
Shift-plage et Ctrl-bascule marchent à travers les fenêtres. Le tri et
la recherche changent explicitement le contexte et réinitialisent la
sélection. L'action « sélectionner les morceaux affichés » (Ctrl+A)
sélectionne les lignes visibles, pas 40 000 morceaux ; une sélection
explicite est bornée à 1 000 occurrences et une demande excessive affiche
une explication. Le contexte de lecture garde sa propre page et son offset
global, indépendant du défilement et d'un changement de vue.

Les requêtes de fenêtres actuelles sont synchrones, bornées et regroupées
par un timer ; aucun chargement de fichier audio n'est requis par ce
défilement. Les pochettes sont demandées uniquement pour les délégués
chargés, dans la présentation avec pochettes. Le défilement rapide sur
un disque dur réel et les tris coûteux sont à mesurer distinctement ;
on ne garantit ni un débit d'images ni une absence de latence sur toute
machine. Un futur worker asynchrone peut améliorer ces cas.

## Preuve locale isolée

Application Qt compilée, bibliothèque de 40 000 métadonnées fictives,
aucun chemin audio, index privé et environnement offscreen sans
réseau, périphérique ni bureau utilisateur. Les trois modes du script
`qt-desktop/tests/large_library.py` passent : première fenêtre 15,81 ms
après initialisation du moteur, Ctrl+End vers le vrai morceau 40 000
29,55 ms (30,47 ms dans le deuxième mode), recherche vers un seul résultat
156,69 ms incluant 120 ms de temporisation. Au milieu le préchargement
reste borné, la sélection de la dernière ligne reste présente, Shift
traverse la frontière 99/100/101. Une liste synthétique 104 positions
alternées conserve exactement B–A–B aux positions 99,100,101, distinctes,
après défilement. Le passage au tri titre décroissant obtient la bonne
première ligne ; recherche puis liste conservent les identités. L'ancien
index est réellement optimisé (521,07 ms sur ce contrôle), données brutes
et source XML identiques, 40 000 champs de recherche restaurés. La méthode
de vérification du bouton de confirmation utilise son action Qt réelle
dans le test offscreen, pas un statut texte volatil.

Les régressions clavier, file de lecture inter-fenêtres/repeat/shuffle
sur 104 silences synthétiques, sélection de liste native A–B–A et
recommandations natives/locales/historiques ont également passé sur la
même logique de navigation, avant les dernières modifications des
recettes de test. Aucune donnée personnelle ni matériel réel.

## Toutes les vues principales de la bibliothèque

La seconde étape étend le modèle à nombre réel d'éléments aux albums,
artistes, genres et compositeurs, ainsi qu'aux cinq colonnes du navigateur
(genre, groupement, compositeur, artiste, album). Chaque vue conserve ses
propres fenêtres de 100 groupes, évince les anciennes, active un groupe
par sa clé réelle plutôt que par un indice de page, et possède une barre
de défilement continue. Les pochettes d'albums sont toujours demandées
seulement par les délégués visibles. Les petites présentations artiste
conservent les en-têtes d'album avec pochettes ; un artiste de plus de
500 morceaux a une liste de morceaux continue à hauteur uniforme et une
colonne Album, évitant la matérialisation de tous les en-têtes d'album.
Les catégories Musique, Tous les médias, récents, films, livres audio et
listes utilisent les mêmes fenêtres de morceaux. Aucun bouton de
pagination ne subsiste dans la navigation principale.

Vérification réelle indépendante, bibliothèque synthétique 40 000 pistes,
6 000 groupes d'albums, 501 artistes dont un de 1 000 pistes, 400 genres,
600 compositeurs. La grille atteint le dernier album et ouvre exactement
son groupe ; la liste des artistes atteint son dernier groupe, la recherche
isole le grand artiste, sa dernière ligne et une sélection à cheval sur deux
fenêtres sont accessibles ; genres/compositeurs et colonne Albums filtrent
exactement le groupe choisi. Les trois modes Qt de la recette 40k passent,
y compris l'ancien index optimisé et les positions distinctes B-A-B de
liste. Première fenêtre 15,53 ms, dernier morceau 29,45 ms (29,37 ms dans
le second mode), recherche 154,52 ms comprenant la temporisation. Mise
à niveau index synthétique 523,20 ms ; source XML et projection brute
identiques. Core catégorie/artist détail 1/1, sélection native,
recommandations natives/historiques et clavier 104 pistes passent.
Aucune musique personnelle ni matériel audio ou USB.

Limite actuelle : la consultation temporaire pendant un import progressif,
le diagnostic de fichiers absents/doublons et les sélectionneurs séparés
utilisés pour la synchronisation de démonstration et Android possèdent
encore leurs commandes de page. Ce ne sont pas les vues principales,
mais ils doivent être virtualisés à leur tour avant de déclarer une
interface intégralement sans pagination. Les requêtes de groupes sont
encore synchrones bornées ; une navigation sur HDD et une mesure de
fluidité image par image restent à effectuer.

## Dialogues et sélecteurs restants : défilement continu

Cette étape remplace la limite précédente : l'aperçu d'import en cours,
le diagnostic doublons/références, les groupes du configurateur local
d'appareils et les morceaux du sélecteur Android n'ont plus de boutons
de page. Les commandes Précédent/Suivant restantes correspondent aux
morceaux en lecture ou à l'historique de navigation, pas à une
pagination. Les API par fenêtres restent internes, avec un maximum de
100 lignes par requête et une cache proche du viewport ; les anciennes
fenêtres sont évincées. Le diagnostic calcule toujours son rapport
complet pour garantir les conflits/identités ; le planificateur Android
conserve les identités de son catalogue en mémoire pour appliquer
sélections/exclusions, mais la vue ne matérialise que des fenêtres
bornées. La prévisualisation d'import ne remplace jamais le maître ITL,
et le changement de fenêtre ne change ni le filtre ni la publication.

Test réel Qt isolé de 220 références fictives : sélection première et
dernière du diagnostic, deux groupes albums de la simulation locale,
premier/dernier morceaux Android, propagation de la liste et exclusion
individuelle, contrôles de destination non déclenchés ; les identités
restent sélectionnées hors cache. Aucun fichier supprimé ou copié dans
ce test, aucun appareil ni destination, XML/catalogue exacts. Les sept
anciens tests de diagnostic (onglets, recherche, revue et export privé)
passent. Les anciennes recettes Android et export portable passent
également sur leur propre dossier de laboratoire et leurs silences
synthétiques, jamais un appareil réel. Les garanties de confirmation
et refus restent inchangées.

L'aperçu progressif réel affiche sa première ligne ~112 ms, le premier
album/pochette avec lecture explicitement lancée et muette ~192 ms
sur les coupures synthétiques ; le cas long de 150 silences reconnus
atteint la ligne 139 encore pendant l'import, garde l'écoute précédente,
puis annule vers 512 ms sans modifier l'ancien catalogue. Annulation
ordinaire et finalisation réussie restent validées. Aucun débit réel
d'analyse ou de disque n'est revendiqué.

Régression finale réelle sur 40 000 métadonnées : les trois modes
complètent toutes les vues, y compris les groupes et le navigateur
à colonnes, la sélection répétée B-A-B, l'ancien index optimisé et
les identités intactes. Première fenêtre 16,63 ms, dernier morceau
31,64 ms (30,60 ms seconde exécution), recherche154,35 ms incluant
120 ms de temporisation. Les tests de création sélection A-B-A et
recommandations natives/historiques passent. La fluidité d'un disque
réel, d'un glissement très rapide ou d'un tri coûteux reste à mesurer,
et il n'existe aucune validation de synchronisation matérielle.
