import { ReactNode, useState } from 'react';
import { Link, useLocation } from 'react-router-dom';
import { Shield, Activity, Menu, X } from 'lucide-react';
import { motion } from 'framer-motion';

interface LayoutProps {
  children: ReactNode;
}

export default function Layout({ children }: LayoutProps) {
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const location = useLocation();

  const menuItems = [
    { icon: Activity, label: 'Dashboard', path: '/' },
  ];

  return (
    <div className="flex h-screen bg-dark-bg text-white overflow-hidden">
      {/* Sidebar */}
      <motion.aside
        initial={false}
        animate={{ width: sidebarOpen ? 280 : 80 }}
        className="bg-dark-card border-r border-gray-800 relative"
      >
        {/* Logo */}
        <div className="h-20 flex items-center justify-between px-6 border-b border-gray-800">
          {sidebarOpen ? (
            <div className="flex items-center space-x-3">
              <div className="w-10 h-10 bg-gradient-cyber rounded-lg flex items-center justify-center">
                <Shield className="w-6 h-6" />
              </div>
              <span className="text-xl font-bold bg-gradient-cyber bg-clip-text text-transparent">
                Tejawut
              </span>
            </div>
          ) : (
            <div className="w-10 h-10 bg-gradient-cyber rounded-lg flex items-center justify-center mx-auto">
              <Shield className="w-6 h-6" />
            </div>
          )}
        </div>

        {/* Toggle Button */}
        <button
          onClick={() => setSidebarOpen(!sidebarOpen)}
          className="absolute -right-3 top-24 w-6 h-6 bg-accent-purple rounded-full flex items-center justify-center hover:scale-110 transition-transform"
        >
          {sidebarOpen ? <X size={14} /> : <Menu size={14} />}
        </button>

        {/* Menu Items */}
        <nav className="mt-8 px-4">
          {menuItems.map((item) => {
            const Icon = item.icon;
            const isActive = location.pathname === item.path;
            
            return (
              <Link
                key={item.path}
                to={item.path}
                className={`
                  flex items-center px-4 py-3 mb-2 rounded-xl transition-all
                  ${isActive 
                    ? 'bg-gradient-cyber text-white' 
                    : 'text-gray-400 hover:bg-dark-hover hover:text-white'
                  }
                `}
              >
                <Icon className="w-5 h-5" />
                {sidebarOpen && (
                  <span className="ml-4 font-medium">{item.label}</span>
                )}
              </Link>
            );
          })}
        </nav>
      </motion.aside>

      {/* Main Content */}
      <main className="flex-1 overflow-y-auto">
        {/* Top Bar */}
        <header className="h-20 bg-dark-card/50 backdrop-blur-xl border-b border-gray-800 flex items-center justify-between px-8">
          <div>
            <h1 className="text-2xl font-bold">Dashboard</h1>
            <p className="text-sm text-gray-400">AI-Powered Penetration Testing Platform</p>
          </div>
        </header>

        {/* Page Content */}
        <div className="p-8">
          {children}
        </div>
      </main>
    </div>
  );
}