"""Finds the terms of the text in a table and prints them one by one."""
import argparse
import csv
import json
import os
import sys

parser = argparse.ArgumentParser()
parser.add_argument("--file", required=True)
args = parser.parse_args()
job = json.load(sys.stdin)  # {"text": …, "from": …, "to": …}


def send(**message):
    # One line of JSON for each piece; flush, or nothing shows until the end.
    print(json.dumps(message, ensure_ascii=False), flush=True)


# Relative paths start in the folder of the plugin.
if not os.path.exists(args.file):
    send(error=f"找不到术语表：{os.path.abspath(args.file)}")
    sys.exit()

text = job["text"].lower()
found = 0
with open(args.file, encoding="utf-8-sig", newline="") as table:
    for row in csv.reader(table):
        if len(row) >= 2 and row[0].strip() and row[0].lower() in text:
            send(delta=("\n" if found else "") + f"{row[0]}  {row[1]}")
            found += 1
if not found:
    send(error="术语表里没有这些词。")
