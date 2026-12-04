import random
import json
import subprocess
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

PROJECT = Path(__file__).resolve().parent.parent
PORT = str(random.randint(2000, 63000))
URL = f"http://127.0.0.1:{PORT}"


def req(method, path, body=None):
    data = json.dumps(body).encode() if body is not None else None
    request = urllib.request.Request(URL + path, data=data, method=method)
    try:
        with urllib.request.urlopen(request) as response:
            raw = response.read()
            status = response.status
    except urllib.error.HTTPError as e:
        raw = e.read()
        status = e.code
    result = json.loads(raw) if raw else None
    print(status, method, path, result)
    return status, result


def start(data_dir):
    server = subprocess.Popen([str(PROJECT / "target/debug/proj3"), data_dir, PORT])
    time.sleep(0.5)
    return server


subprocess.run(["cargo", "build", "--quiet"], cwd=PROJECT, check=True)
tmp = tempfile.mkdtemp()
Path(tmp, "users.csv").write_text("id,name\n1,jan\n2,janek\n")
Path(tmp, "bad.csv").write_text("x,blalalall\n")
db = str(Path(tmp, "db"))

server = start(db)

status, info = req("GET", "/system/info")
assert status == 200

status, table_id = req("PUT", "/table", {"name": "users", "columns": [{"name": "id", "type": "INT64"}, {"name": "name", "type": "VARCHAR"}]})
assert status == 200

status, _ = req("PUT", "/table", {"name": "users", "columns": [{"name": "id", "type": "INT64"}]})
assert status == 400

status, _ = req("GET", "/tables")
assert status == 200

status, _ = req("GET", f"/table/{table_id}")
assert status == 200

status, _ = req("GET", "/table/garbage")
assert status == 404

status, copy_id = req("POST", "/query", {"queryDefinition": {"sourceFilepath": f"{tmp}/users.csv", "destinationTableName": "users", "doesCsvContainHeader": True}})
assert status == 200

status, bad_id = req("POST", "/query", {"queryDefinition": {"sourceFilepath": f"{tmp}/bad.csv", "destinationTableName": "users"}})
assert status == 200

status, _ = req("POST", "/query", {"queryDefinition": {"sourceFilepath": f"{tmp}/users.csv", "destinationTableName": "nope"}})
assert status == 400

time.sleep(0.5)

status, select_id = req("POST", "/query", {"queryDefinition": {"columnClauses": [{"tableName": "users", "columnName": "id"}, {"tableName": "users", "columnName": "name"}]}})
assert status == 200

time.sleep(0.5)

status, query = req("GET", f"/query/{copy_id}")
assert status == 200 and query["status"] == "COMPLETED"

status, query = req("GET", f"/query/{bad_id}")
assert status == 200 and query["status"] == "FAILED"

status, _ = req("GET", f"/error/{bad_id}")
assert status == 200

status, _ = req("GET", f"/error/{copy_id}")
assert status == 400

status, result = req("GET", f"/result/{select_id}")
assert status == 200 and result[0]["columns"] == [[1, 2], ["jan", "janek"]]

status, _ = req("GET", f"/result/{copy_id}")
assert status == 400

status, _ = req("GET", "/query/garbage")
assert status == 404

server.terminate()
server.wait()
server = start(db)

status, tables = req("GET", "/tables")
assert status == 200 and len(tables) == 1

status, _ = req("DELETE", f"/table/{table_id}")
assert status == 200

status, _ = req("DELETE", f"/table/{table_id}")
assert status == 404

server.terminate()
print("all passed")
