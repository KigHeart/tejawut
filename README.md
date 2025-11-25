# 🔥 Tejawut - AI-Powered Penetration Testing Platform

**Inspired by Sara Pentest, built to do everything and more.**

## 🎯 Overview

Tejawut is an autonomous AI-powered penetration testing platform that combines:
- **Multi-agent AI architecture** for intelligent vulnerability discovery
- **Real-time exploitation** with human validation
- **PTaaS platform** with continuous testing capabilities
- **Rust backend** for performance and security
- **Modern React frontend** for intuitive dashboards

## 🏗️ Architecture
```
┌─────────────────────────────────────────────────────────┐
│                    Frontend (React)                      │
│  Dashboard | Reports | Asset Management | Live Testing   │
└─────────────────────┬───────────────────────────────────┘
                      │ REST API / WebSocket
┌─────────────────────┴───────────────────────────────────┐
│              Backend (Rust + FastAPI)                    │
│  API Gateway | Auth | Task Queue | WebSocket Server     │
└─────────────────────┬───────────────────────────────────┘
                      │
┌─────────────────────┴───────────────────────────────────┐
│                 Agent Orchestrator                       │
│           (Rust - Multi-threaded execution)              │
└───┬────────┬────────┬────────┬────────┬────────┬────────┘
    │        │        │        │        │        │
┌───▼──┐ ┌──▼───┐ ┌──▼───┐ ┌──▼───┐ ┌──▼───┐ ┌──▼────┐
│Discov││Recon │ │Attack│ │Exploi│ │Verify│ │Report│
│ery   ││Agents│ │Vector│ │t Agt │ │Agent │ │Agent │
└──────┘ └──────┘ └──────┘ └──────┘ └──────┘ └──────┘
```

## 🚀 Features

### Phase 1: Discovery & Reconnaissance
- **Network scanning** (Nmap, Masscan)
- **Subdomain enumeration** (Amass, Subfinder)
- **Service fingerprinting**
- **Technology detection**

### Phase 2: Attack Planning
- **CVE correlation** with live databases
- **TTP mapping** (MITRE ATT&CK)
- **Attack path prioritization**
- **Multi-agent task decomposition**

### Phase 3: Controlled Exploitation
- **Web vulnerabilities** (SQLi, XSS, CSRF, SSRF)
- **Network attacks** (SSH bruteforce, RCE)
- **API testing** (broken auth, injection)
- **Safe, sandboxed execution**

### Phase 4: Verification & Validation
- **Independent verification** of all findings
- **False positive elimination**
- **Proof-of-Concept generation**
- **Impact assessment**

### Phase 5: Reporting & Intelligence
- **Detailed technical reports**
- **Executive summaries**
- **Remediation guidance**
- **Export to Jira, Slack, SIEM**

## 🛠️ Tech Stack

- **Backend**: Rust (Actix-web, Tokio, Diesel)
- **API Layer**: Python FastAPI
- **Frontend**: React + TypeScript + TailwindCSS
- **Database**: PostgreSQL + Redis
- **Message Queue**: RabbitMQ / Redis Queue
- **AI/LLM**: OpenAI API, Anthropic Claude
- **Tools Integration**: Docker containers for security tools

## 📦 Installation
```bash
# Clone repository
git clone https://github.com/KigHeart/tejawut.git
cd tejawut

# Setup backend (Rust)
cd backend
cargo build --release

# Setup frontend
cd ../frontend
npm install

# Setup Python API
cd ../api
python -m venv venv
source venv/bin/activate  # On Windows: venv\Scripts\activate
pip install -r requirements.txt

# Run migrations
./scripts/setup_database.sh

# Start services
docker-compose up -d
```

## 🔧 Configuration

Edit `config/agents.yaml` to configure AI agents:
```yaml
agents:
  discovery:
    enabled: true
    timeout: 300
    tools: [nmap, masscan]
  
  llm:
    provider: anthropic
    model: claude-sonnet-4-20250514
    api_key: ${ANTHROPIC_API_KEY}
```

## 📖 Documentation

- [Architecture Guide](docs/architecture.md)
- [API Reference](docs/api.md)
- [Agent Development](docs/agents.md)
- [Setup Guide](docs/setup.md)

## 🤝 Contributing

Contributions welcome! See [CONTRIBUTING.md](CONTRIBUTING.md)

## 📄 License

MIT License - See [LICENSE](LICENSE)

## ⚠️ Legal Disclaimer

Tejawut is intended for **authorized security testing only**. 
Users must obtain proper authorization before testing any systems.
Unauthorized access to computer systems is illegal.

---

**Built with 🔥 by the Tejawut Team**
