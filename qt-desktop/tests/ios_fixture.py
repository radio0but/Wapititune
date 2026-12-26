# SPDX-License-Identifier: AGPL-3.0-only
"""Original synthetic Music-like schema based on documented column names,
never copied from a real Apple device. Leave connection open for WAL test."""
import sqlite3
def make_fixture(path, unresolved=True):
    db=sqlite3.connect(path)
    db.executescript("""
PRAGMA journal_mode=WAL;
PRAGMA wal_autocheckpoint=0;
CREATE TABLE item(item_pid INTEGER PRIMARY KEY,item_artist_pid INTEGER,album_pid INTEGER,in_my_library INTEGER,media_type INTEGER);
CREATE TABLE item_extra(item_pid INTEGER PRIMARY KEY,title TEXT,total_time_ms REAL,file_size INTEGER);
CREATE TABLE item_store(item_pid INTEGER PRIMARY KEY,sync_id INTEGER);
CREATE TABLE item_artist(item_artist_pid INTEGER PRIMARY KEY,item_artist TEXT);
CREATE TABLE album(album_pid INTEGER PRIMARY KEY,album TEXT);
CREATE TABLE container(container_pid INTEGER PRIMARY KEY,sync_id INTEGER,name TEXT,is_hidden INTEGER,distinguished_kind INTEGER,parent_pid INTEGER,smart_is_folder INTEGER,smart_is_dynamic INTEGER,smart_is_filtered INTEGER,smart_is_genius INTEGER);
CREATE TABLE container_item(container_item_pid INTEGER PRIMARY KEY,container_pid INTEGER,item_pid INTEGER,position INTEGER);
CREATE TABLE db_info(db_pid INTEGER,primary_container_pid INTEGER);
INSERT INTO item VALUES(1,10,20,1,8),(2,10,20,1,8),(3,10,20,0,8);
INSERT INTO item_extra VALUES(1,'Route de nuit',3000,100),(2,'Virage nord',3000,200),(3,'Titre non résolu',0,0);
INSERT INTO item_store VALUES(1,-1),(2,42),(3,0);
INSERT INTO item_artist VALUES(10,'Groupe fictif');
INSERT INTO album VALUES(20,'Album fictif');
INSERT INTO container VALUES(100,100,'Bibliothèque',1,0,0,0,0,0,0),(200,0,'Liste créée sur iPad simulé',0,0,0,0,0,0,0);
INSERT INTO db_info VALUES(1234,100);
INSERT INTO container_item VALUES(1,200,2,0),(2,200,1,1),(3,200,2,2);
PRAGMA user_version=2410000;
PRAGMA wal_checkpoint(TRUNCATE);
""")
    db.execute("INSERT INTO container_item VALUES(4,200,?,3)",(3 if unresolved else 1,))
    db.commit()
    return db
