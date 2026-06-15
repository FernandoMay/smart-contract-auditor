import pytest
from unittest.mock import MagicMock
import sys

sys.modules["torch"] = MagicMock()
sys.modules["transformers"] = MagicMock()

sys.path.insert(0, __file__.rsplit("\\", 1)[0])
from main import app, Vulnerability, AuditResponse
from fastapi.testclient import TestClient


@pytest.fixture
def client():
    return TestClient(app)


class TestAIEndpoints:
    def test_health(self, client):
        resp = client.get("/health")
        assert resp.status_code == 200
        assert resp.json() == {"status": "ok"}

    def test_analyze_solidity(self, client):
        resp = client.post("/analyze", json={"source_code": "contract Test {}", "language": "solidity"})
        assert resp.status_code == 200
        data = resp.json()
        assert "vulnerabilities" in data
        assert "summary" in data
        assert len(data["vulnerabilities"]) == 2
        assert data["vulnerabilities"][0]["name"] == "Patrón de Reentrancia Potencial"

    def test_analyze_rust(self, client):
        resp = client.post("/analyze", json={"source_code": "fn main() {}", "language": "rust"})
        assert resp.status_code == 200

    def test_analyze_cairo(self, client):
        resp = client.post("/analyze", json={"source_code": "func main(){}", "language": "cairo"})
        assert resp.status_code == 200


class TestPydanticModels:
    def test_vulnerability_model(self):
        v = Vulnerability(name="Test", description="Desc", severity="High", line=42)
        assert v.name == "Test"
        assert v.severity == "High"
        assert v.line == 42

    def test_audit_response_model(self):
        vulns = [Vulnerability(name="V1", description="D1", severity="Low")]
        resp = AuditResponse(vulnerabilities=vulns, summary="Summary")
        assert len(resp.vulnerabilities) == 1
        assert resp.summary == "Summary"
