from fastapi import FastAPI, HTTPException
from pydantic import BaseModel
from typing import List, Optional
import uvicorn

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

@app.get("/health")
async def health_check():
    return {"status": "ok"}

@app.post("/analyze", response_model=AuditResponse)
async def analyze_contract(request: AuditRequest):
    # Simulación de análisis con IA
    # En una implementación real, aquí se llamaría a un modelo de ML/NLP
    print(f"Analizando contrato en {request.language} con IA...")
    
    vulnerabilities = [
        Vulnerability(
            name="Patrón de Reentrancia Potencial",
            description="Se ha detectado un patrón que podría ser vulnerable a ataques de reentrancia.",
            severity="High",
            line=42
        ),
        Vulnerability(
            name="Falta de Validación de Entradas",
            description="Algunas entradas de funciones públicas no están siendo validadas correctamente.",
            severity="Medium",
            line=15
        )
    ]
    
    return AuditResponse(
        vulnerabilities=vulnerabilities,
        summary="El análisis de IA ha identificado 2 vulnerabilidades potenciales. Se recomienda una revisión manual y la ejecución de fuzzing."
    )

if __name__ == "__main__":
    uvicorn.run(app, host="0.0.0.0", port=8000)
