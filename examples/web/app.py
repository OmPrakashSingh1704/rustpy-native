"""A FastAPI app with a compiled module:

    pip install "fastapi[standard]"
    rustpy build --module matching.py
    fastapi dev app.py

Then open http://127.0.0.1:8000/search?text=Jhon in a browser. Without the second
line, Python uses matching.py itself: the same results, only slower.
"""
from fastapi import FastAPI, HTTPException

import matching

app = FastAPI()
FIRST = ["John", "Joan", "Maria", "Mario", "Ahmed", "Aisha", "Wei", "Priya", "Lucas", "Sofia"]
LAST = ["Smith", "Garcia", "Khan", "Li", "Sharma", "Silva", "Müller", "Rossi", "Novak", "Tanaka"]
NAMES = [f"{first} {last}" for first in FIRST for last in LAST]


@app.get("/search")
def search(text: str, count: int = 3):
    try:
        found = matching.closest(text, NAMES, count)
    except ValueError as error:
        raise HTTPException(400, str(error))
    return [{"name": name, "distance": distance} for name, distance in found]
