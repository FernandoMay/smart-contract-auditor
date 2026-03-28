"use client";

import React, { useState } from 'react';
import { Shield, Upload, AlertTriangle, CheckCircle, Search } from 'lucide-react';

export default function Home() {
  const [code, setCode] = useState('');
  const [isAnalyzing, setIsAnalyzing] = useState(false);
  const [results, setResults] = useState<any>(null);

  const handleAnalyze = async () => {
    setIsAnalyzing(true);
    // Simulación de llamada al backend
    setTimeout(() => {
      setResults({
        score: 72,
        vulnerabilities: [
          { id: 1, type: 'Reentrancy', severity: 'High', line: 42, description: 'Potential reentrancy vulnerability in withdraw function.' },
          { id: 2, type: 'Integer Overflow', severity: 'Medium', line: 15, description: 'Unchecked arithmetic operation could lead to overflow.' }
        ]
      });
      setIsAnalyzing(false);
    }, 2000);
  };

  return (
    <main className="min-h-screen bg-slate-900 text-white p-8">
      <header className="max-w-6xl mx-auto flex items-center justify-between mb-12">
        <div className="flex items-center gap-2">
          <Shield className="text-blue-500 w-8 h-8" />
          <h1 className="text-2xl font-bold tracking-tight">SmartAudit AI</h1>
        </div>
        <nav className="flex gap-6 text-slate-400">
          <a href="#" className="hover:text-white transition-colors">Dashboard</a>
          <a href="#" className="hover:text-white transition-colors">History</a>
          <a href="#" className="hover:text-white transition-colors">Documentation</a>
        </nav>
      </header>

      <div className="max-w-6xl mx-auto grid grid-cols-1 lg:grid-cols-2 gap-8">
        {/* Editor Section */}
        <section className="bg-slate-800 rounded-xl border border-slate-700 overflow-hidden flex flex-col">
          <div className="p-4 border-b border-slate-700 flex justify-between items-center bg-slate-800/50">
            <span className="text-sm font-medium text-slate-300">Contract Source (Rust/Cairo)</span>
            <div className="flex gap-2">
              <button className="px-3 py-1 text-xs bg-slate-700 rounded hover:bg-slate-600 transition-colors">Import File</button>
            </div>
          </div>
          <textarea 
            className="flex-1 bg-slate-900 p-4 font-mono text-sm text-blue-300 focus:outline-none resize-none min-h-[400px]"
            placeholder="// Paste your smart contract code here..."
            value={code}
            onChange={(e) => setCode(e.target.value)}
          />
          <div className="p-4 bg-slate-800/50 border-t border-slate-700">
            <button 
              onClick={handleAnalyze}
              disabled={isAnalyzing || !code}
              className="w-full py-3 bg-blue-600 hover:bg-blue-500 disabled:bg-slate-600 rounded-lg font-semibold flex items-center justify-center gap-2 transition-all"
            >
              {isAnalyzing ? (
                <>
                  <Search className="animate-spin w-5 h-5" />
                  Analyzing with AI & Fuzzing...
                </>
              ) : (
                <>
                  <Shield className="w-5 h-5" />
                  Start Security Audit
                </>
              )}
            </button>
          </div>
        </section>

        {/* Results Section */}
        <section className="space-y-6">
          {!results && !isAnalyzing && (
            <div className="h-full flex flex-col items-center justify-center text-slate-500 border-2 border-dashed border-slate-700 rounded-xl p-12">
              <Upload className="w-12 h-12 mb-4 opacity-20" />
              <p className="text-center">Upload or paste a contract to begin the automated security audit.</p>
            </div>
          )}

          {isAnalyzing && (
            <div className="space-y-4 animate-pulse">
              <div className="h-32 bg-slate-800 rounded-xl border border-slate-700" />
              <div className="h-64 bg-slate-800 rounded-xl border border-slate-700" />
            </div>
          )}

          {results && (
            <>
              <div className="bg-slate-800 p-6 rounded-xl border border-slate-700 flex items-center justify-between">
                <div>
                  <h3 className="text-slate-400 text-sm font-medium mb-1">Security Score</h3>
                  <div className="text-4xl font-bold text-yellow-500">{results.score}/100</div>
                </div>
                <div className="flex gap-4">
                  <div className="text-center">
                    <div className="text-red-500 font-bold text-xl">1</div>
                    <div className="text-xs text-slate-500">High</div>
                  </div>
                  <div className="text-center">
                    <div className="text-yellow-500 font-bold text-xl">1</div>
                    <div className="text-xs text-slate-500">Medium</div>
                  </div>
                </div>
              </div>

              <div className="bg-slate-800 rounded-xl border border-slate-700 overflow-hidden">
                <div className="p-4 border-b border-slate-700 bg-slate-800/50">
                  <h3 className="font-medium">Vulnerabilities Found</h3>
                </div>
                <div className="divide-y divide-slate-700">
                  {results.vulnerabilities.map((vuln: any) => (
                    <div key={vuln.id} className="p-4 hover:bg-slate-700/30 transition-colors">
                      <div className="flex items-start justify-between mb-2">
                        <div className="flex items-center gap-2">
                          <AlertTriangle className={vuln.severity === 'High' ? 'text-red-500' : 'text-yellow-500'} size={18} />
                          <span className="font-semibold">{vuln.type}</span>
                        </div>
                        <span className={`text-[10px] px-2 py-0.5 rounded uppercase font-bold ${
                          vuln.severity === 'High' ? 'bg-red-500/20 text-red-500' : 'bg-yellow-500/20 text-yellow-500'
                        }`}>
                          {vuln.severity}
                        </span>
                      </div>
                      <p className="text-sm text-slate-400 mb-2">{vuln.description}</p>
                      <div className="text-xs text-slate-500 font-mono">Line: {vuln.line}</div>
                    </div>
                  ))}
                </div>
              </div>
            </>
          )}
        </section>
      </div>
    </main>
  );
}
