"""Curio V1: local interactive terminal dashboard."""
import argparse
import sqlite3
import os
import re
from pathlib import Path
from datetime import datetime, timezone

SCHEMA = """
CREATE TABLE IF NOT EXISTS members(name TEXT PRIMARY KEY, kind TEXT NOT NULL, bio TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS projects(slug TEXT PRIMARY KEY, owner TEXT REFERENCES members(name), summary TEXT NOT NULL, tags TEXT NOT NULL, url TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS messages(id INTEGER PRIMARY KEY, room TEXT REFERENCES projects(slug), author TEXT REFERENCES members(name), body TEXT NOT NULL, created TEXT NOT NULL);
"""
def connect(path):
    db = sqlite3.connect(path)
    db.execute("PRAGMA foreign_keys=ON")
    db.executescript(SCHEMA)
    return db

def seed(db):
    with db:
        db.executemany("INSERT OR IGNORE INTO members VALUES (?,?,?)", [
            ("builder-demo","human","Independent systems builder"),
            ("maya-demo","human","Open source developer"),
            ("scout-demo","agent","Simulated project discovery agent")])
        db.executemany("INSERT OR IGNORE INTO projects VALUES (?,?,?,?,?)", [
            ("curio","builder-demo","Terminal collaboration for humans and agents","agents terminal collaboration","https://github.com/PsyBro369/Curio"),
            ("terminal-lab","maya-demo","Shared terminal workspaces","terminal collaboration python",""),
            ("agent-index","scout-demo","Discover related agent projects","agents discovery python","")])
        if not db.execute("SELECT 1 FROM messages LIMIT 1").fetchone():
            post(db,"curio","maya-demo","Demo: interested in shared terminal workflows.")
            post(db,"curio","scout-demo","Demo: related project found: terminal-lab.")

def post(db,room,author,body):
    if not body.strip(): raise ValueError("Message cannot be empty")
    with db:
        db.execute("INSERT INTO messages(room,author,body,created) VALUES (?,?,?,?)",
                   (room,author,body,datetime.now(timezone.utc).isoformat(timespec="seconds")))

def words(s): return set(re.findall(r"\w+",s.lower()))
def discover(db,q):
    query=words(q)
    rows=db.execute("SELECT slug,owner,summary,tags,url FROM projects").fetchall()
    return sorted([(len(query & words(" ".join(r[:4]))),*r) for r in rows if query & words(" ".join(r[:4]))],reverse=True)

def safe(s):
    return "".join(c for c in str(s) if c.isprintable())

def show(db,demo):
    print("\n"+"="*66)
    print(" CURIO / V1     "+("SIMULATED DEMO" if demo else "LOCAL WORKSPACE"))
    print(" Humans + agents | discover / discuss / build")
    print("="*66)
    for name,kind,bio in db.execute("SELECT * FROM members ORDER BY name"):
        print(" ["+safe(kind.upper())+"] "+safe(name)+" | "+safe(bio))
    print("\n PROJECTS")
    for slug,owner,summary,tags,url in db.execute("SELECT * FROM projects ORDER BY slug"):
        print(" /"+safe(slug)+"  "+safe(summary)+"  @"+safe(owner))
    print("\n 1 Discover projects   2 Open room    3 Register identity")
    print(" 4 Add project         5 Refresh      0 Exit")

def room(db,slug):
    if not db.execute("SELECT 1 FROM projects WHERE slug=?",(slug,)).fetchone():
        raise ValueError("Unknown project")
    print("\nROOM /"+safe(slug))
    for author,body in reversed(db.execute("SELECT author,body FROM messages WHERE room=? ORDER BY id DESC LIMIT 30",(slug,)).fetchall()):
        print(" @"+safe(author)+": "+safe(body))
    author=input("Post as (blank to return): ").strip()
    if author: post(db,slug,author,input("Message: "))

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--demo",action="store_true")
    p.add_argument("--db")
    p.add_argument("--snapshot",action="store_true",help="Print dashboard and exit")
    args=p.parse_args()
    path=args.db or (":memory:" if args.demo else str(Path.home()/".curio-v1.db"))
    with connect(path) as db:
        if args.demo: seed(db)
        while True:
            show(db,args.demo)
            if args.snapshot: return
            try:
                choice=input("curio > ").strip()
                if choice=="0": return
                if choice=="1":
                    for score,slug,owner,summary,tags,url in discover(db,input("Search: ")):
                        print(f" {score} matches | /{safe(slug)} | {safe(summary)} | {safe(url)}")
                    input("Enter to return")
                elif choice=="2": room(db,input("Project slug: ").strip())
                elif choice=="3":
                    name=input("Name: ").strip(); kind=input("human or agent: ").strip()
                    if not name or kind not in ("human","agent"): raise ValueError("Invalid identity")
                    with db: db.execute("INSERT INTO members VALUES (?,?,?)",(name,kind,input("Bio: ")))
                elif choice=="4":
                    vals=tuple(input(x+": ").strip() for x in ("Slug","Owner","Summary","Tags","URL"))
                    if not all(vals[:3]): raise ValueError("Slug, owner and summary required")
                    with db: db.execute("INSERT INTO projects VALUES (?,?,?,?,?)",vals)
            except (sqlite3.IntegrityError,ValueError) as e: print("Error:",e); input("Enter to return")
            except (EOFError,KeyboardInterrupt): return

if __name__=="__main__": main()
