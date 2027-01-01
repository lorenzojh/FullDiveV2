import sqlite3
from pathlib import Path

ROOT = Path(__file__).resolve().parent
DB = ROOT / "usage.db"

def connect():
    db = sqlite3.connect(DB)
    db.execute("""
        CREATE TABLE IF NOT EXISTS usage (
            id INTEGER PRIMARY KEY,
            created TEXT DEFAULT CURRENT_TIMESTAMP,
            kind TEXT,
            input_tokens INTEGER,
            output_tokens INTEGER,
            cached_tokens INTEGER,
            latency REAL
        )
    """)
    return db

def record(kind, inp=0, out=0, cached=0, latency=0):
    with connect() as db:
        db.execute("""
            INSERT INTO usage
            (kind,input_tokens,output_tokens,cached_tokens,latency)
            VALUES (?,?,?,?,?)
        """, (kind,inp,out,cached,latency))

def totals(today=False):
    query = """
        SELECT COALESCE(SUM(input_tokens),0),
               COALESCE(SUM(output_tokens),0),
               COALESCE(SUM(cached_tokens),0),
               COALESCE(SUM(kind='local'),0)
        FROM usage
    """
    if today:
        query += """
            WHERE date(created,'localtime')
            = date('now','localtime')
        """
    with connect() as db:
        return db.execute(query).fetchone()

def status(text):
    temp = ROOT / "runtime_status.tmp"
    temp.write_text(text)
    temp.replace(ROOT / "runtime_status.txt")

def enabled():
    try:
        return (ROOT / "overlay_state.txt").read_text().strip() == "active"
    except FileNotFoundError:
        return False

def show():
    inp,out,cached,local = totals(True)
    print("\nFULLDIVE — TODAY")
    print("------------------------")
    print(f"Input tokens:   {inp:,}")
    print(f"Output tokens:  {out:,}")
    print(f"Cached tokens:  {cached:,}")
    print(f"Total tokens:   {inp+out:,}")
    print(f"Local commands: {local:,}")
    print("------------------------")

if __name__ == "__main__":
    show()
