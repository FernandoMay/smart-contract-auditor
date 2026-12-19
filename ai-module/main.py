"""Heuristic auditor module.

Rule-based POC: it does NOT call an ML model. Each finding is traceable to a
matched line, and the summary never claims the contract is safe.
"""
import re
from typing import List, Optional

import uvicorn
from fastapi import FastAPI
from pydantic import BaseModel

app = FastAPI(title="AI Auditor Module")


class AuditRequest(BaseModel):
    source_code: str
    language: str


class Vulnerability(BaseModel):
    name: str
    description: str
    severity: str
    line: Optional[int] = None


class AuditResponse(BaseModel):
    vulnerabilities: List[Vulnerability]
    summary: str


# (pattern, name, description, severity)
RULES = [
    (
        re.compile(r"\bunsafe\b"),
        "Bloque unsafe",
        "Uso de código inseguro que puede romper la seguridad de memoria.",
        "High",
    ),
    (
        re.compile(r"\.unwrap\(\)"),
        "unwrap() sin manejo de error",
        "Un unwrap puede abortar el contrato ante un error.",
        "Medium",
    ),
    (
        re.compile(r"\.expect\("),
        "expect() sin manejo de error",
        "Igual que unwrap: panic si el valor no existe.",
        "Medium",
    ),
    (
        re.compile(r"tx\.origin"),
        "Uso de tx.origin",
        "tx.origin facilita ataques de phishing; usar msg.sender.",
        "High",
    ),
    (
        re.compile(r"call\.value|\.transfer\(|\.send\("),
        "Transferencia de valor externa",
        "Posible patrón de reentrancia: revisar checks-effects-interactions.",
        "High",
    ),
    (
        re.compile(r"for\s*\(.*\.length"),
        "Bucle sobre longitud dinámica",
        "Posible DoS por gas si la colección crece.",
        "Low",
    ),
]


def analyze_source(source_code: str) -> List[Vulnerability]:
    """Match each line against the rule set; return findings with line numbers."""
    findings: List[Vulnerability] = []
    for number, line in enumerate(source_code.splitlines(), start=1):
        for pattern, name, description, severity in RULES:
            if pattern.search(line):
                findings.append(
                    Vulnerability(
                        name=name,
                        description=description,
                        severity=severity,
                        line=number,
                    )
                )
    return findings


@app.get("/health")
async def health_check():
    return {"status": "ok"}


@app.post("/analyze", response_model=AuditResponse)
async def analyze_contract(request: AuditRequest):
    vulnerabilities = analyze_source(request.source_code)
    if vulnerabilities:
        summary = (
            f"Se identificaron {len(vulnerabilities)} hallazgos heurísticos en "
            f"{request.language}. Requiere revisión manual."
        )
    else:
        summary = (
            f"Sin hallazgos heurísticos en {request.language}. "
            "Esto no garantiza que el contrato sea seguro."
        )
    return AuditResponse(vulnerabilities=vulnerabilities, summary=summary)


if __name__ == "__main__":
    uvicorn.run(app, host="0.0.0.0", port=8000)
