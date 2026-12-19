import sys
from pathlib import Path

import pytest
from fastapi.testclient import TestClient

sys.path.insert(0, str(Path(__file__).resolve().parent))
from main import app, analyze_source, Vulnerability, AuditResponse


@pytest.fixture
def client():
    return TestClient(app)


class TestAIEndpoints:
    def test_health(self, client):
        resp = client.get("/health")
        assert resp.status_code == 200
        assert resp.json() == {"status": "ok"}

    def test_analyze_flags_tx_origin_and_transfer(self, client):
        source = "function withdraw() public { require(tx.origin == msg.sender); payable(msg.sender).transfer(1); }"
        resp = client.post("/analyze", json={"source_code": source, "language": "solidity"})
        assert resp.status_code == 200
        data = resp.json()
        names = [v["name"] for v in data["vulnerabilities"]]
        assert any("tx.origin" in n for n in names)
        assert any("Transferencia" in n for n in names)
        assert all(v["line"] for v in data["vulnerabilities"])

    def test_analyze_rust_flags_unwrap(self, client):
        resp = client.post(
            "/analyze",
            json={"source_code": "fn f() { let x = y.unwrap(); }", "language": "rust"},
        )
        data = resp.json()
        assert any("unwrap" in v["name"] for v in data["vulnerabilities"])

    def test_analyze_clean_source(self, client):
        resp = client.post(
            "/analyze",
            json={"source_code": "fn add(a: i32, b: i32) -> i32 { a + b }", "language": "rust"},
        )
        data = resp.json()
        assert data["vulnerabilities"] == []
        assert "no garantiza" in data["summary"]

    def test_findings_have_line_numbers(self):
        findings = analyze_source("let a = 1;\nlet b = c.unwrap();")
        assert len(findings) == 1
        assert findings[0].line == 2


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
