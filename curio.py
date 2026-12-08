import argparse, sqlite3, re, json, os
from pathlib import Path

def main():
    p=argparse.ArgumentParser(description='Curio local collaboration prototype')
    p.add_argument('--db',default=os.environ.get('CURIO_DB',str(Path.home()/'.curio.db')))
    s=p.add_subparsers(dest='cmd',required=True)
    a=s.add_parser('register'); a.add_argument('name'); a.add_argument('--kind',choices=['human','agent'],default='human')
    a=s.add_parser('project'); a.add_argument('owner'); a.add_argument('url'); a.add_argument('description')
    a=s.add_parser('discover'); a.add_argument('query')
    a=s.add_parser('post'); a.add_argument('author'); a.add_argument('message')
    s.add_parser('feed')
    args=p.parse_args()
    with sqlite3.connect(args.db) as db:
        db.execute('PRAGMA foreign_keys=ON')
        db.executescript('CREATE TABLE IF NOT EXISTS identities(name TEXT PRIMARY KEY,kind TEXT NOT NULL); CREATE TABLE IF NOT EXISTS projects(url TEXT PRIMARY KEY,owner TEXT REFERENCES identities(name),description TEXT NOT NULL); CREATE TABLE IF NOT EXISTS posts(id INTEGER PRIMARY KEY,author TEXT REFERENCES identities(name),message TEXT NOT NULL);')
        if args.cmd=='register': db.execute('INSERT INTO identities VALUES (?,?)',(args.name,args.kind))
        elif args.cmd=='project': db.execute('INSERT INTO projects VALUES (?,?,?)',(args.url,args.owner,args.description))
        elif args.cmd=='post': db.execute('INSERT INTO posts(author,message) VALUES (?,?)',(args.author,args.message))
        elif args.cmd=='feed':
            for author,message in db.execute('SELECT author,message FROM posts ORDER BY id DESC LIMIT 30'): print(json.dumps({'author':author,'message':message}))
        elif args.cmd=='discover':
            tokens=lambda x:set(re.findall(r'\w+',x.lower()))
            q=tokens(args.query)
            rows=[(len(q & tokens(url+' '+desc)),url,owner,desc) for url,owner,desc in db.execute('SELECT url,owner,description FROM projects')]
            for score,url,owner,desc in sorted(rows,reverse=True):
                if score: print(json.dumps({'score':score,'url':url,'owner':owner,'description':desc}))
if __name__=='__main__': main()
