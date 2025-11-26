import { motion } from 'framer-motion';
import { Shield, AlertTriangle, CheckCircle, Activity } from 'lucide-react';
import { useQuery } from '@tanstack/react-query';
import apiService from '../services/api';

export default function Dashboard() {
  // Fetch stats from backend
  const { data: stats, isLoading: statsLoading } = useQuery({
    queryKey: ['stats'],
    queryFn: apiService.getStats,
    refetchInterval: 5000, // Refetch every 5 seconds
  });

  // Fetch scans from backend
  const { data: scans, isLoading: scansLoading } = useQuery({
    queryKey: ['scans'],
    queryFn: apiService.getScans,
    refetchInterval: 3000, // Refetch every 3 seconds
  });

  const statsData = [
    { 
      label: 'Total Scans', 
      value: stats?.total_scans?.toLocaleString() || '---', 
      change: '+12%', 
      icon: Activity, 
      color: 'cyan' 
    },
    { 
      label: 'Critical Findings', 
      value: stats?.critical_findings?.toString() || '---', 
      change: '-8%', 
      icon: AlertTriangle, 
      color: 'pink' 
    },
    { 
      label: 'Assets Protected', 
      value: stats?.assets_protected?.toString() || '---', 
      change: '+5%', 
      icon: Shield, 
      color: 'purple' 
    },
    { 
      label: 'Resolved Issues', 
      value: stats?.resolved_issues?.toLocaleString() || '---', 
      change: '+15%', 
      icon: CheckCircle, 
      color: 'blue' 
    },
  ];

  return (
    <div className="space-y-6">
      {/* Stats Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
        {statsData.map((stat, idx) => {
          const Icon = stat.icon;
          return (
            <motion.div
              key={stat.label}
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ delay: idx * 0.1 }}
              className="bg-dark-card p-6 rounded-2xl border border-gray-800 hover:border-gray-700 transition-all"
            >
              <div className="flex items-start justify-between">
                <div>
                  <p className="text-gray-400 text-sm mb-2">{stat.label}</p>
                  <h3 className="text-3xl font-bold mb-2">
                    {statsLoading ? (
                      <span className="animate-pulse">...</span>
                    ) : (
                      stat.value
                    )}
                  </h3>
                  <span className={`text-sm ${stat.change.startsWith('+') ? 'text-green-500' : 'text-red-500'}`}>
                    {stat.change} vs last week
                  </span>
                </div>
                <div className="w-12 h-12 bg-gray-800 rounded-xl flex items-center justify-center">
                  <Icon className="w-6 h-6 text-accent-cyan" />
                </div>
              </div>
            </motion.div>
          );
        })}
      </div>

      {/* Welcome Card */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        className="bg-gradient-cyber p-8 rounded-2xl text-white"
      >
        <h2 className="text-3xl font-bold mb-2">Welcome to Tejawut 🔥</h2>
        <p className="text-lg opacity-90">Your AI-powered penetration testing platform is ready.</p>
      </motion.div>

      {/* Active Scans */}
      {scans && scans.length > 0 && (
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          className="bg-dark-card p-6 rounded-2xl border border-gray-800"
        >
          <h3 className="text-xl font-bold mb-4">Active Scans</h3>
          <div className="space-y-3">
            {scans.map((scan) => (
              <div key={scan.id} className="p-4 bg-dark-hover rounded-xl border border-gray-800">
                <div className="flex items-center justify-between mb-2">
                  <div className="flex items-center space-x-3">
                    <Activity className="w-5 h-5 text-accent-cyan" />
                    <span className="font-medium">{scan.target}</span>
                    <span className={`px-2 py-1 rounded-full text-xs ${
                      scan.status === 'running' 
                        ? 'bg-accent-cyan/20 text-accent-cyan' 
                        : 'bg-green-500/20 text-green-500'
                    }`}>
                      {scan.status}
                    </span>
                  </div>
                  <span className="text-sm text-gray-400">{scan.agent}</span>
                </div>
                <div className="w-full bg-dark-bg rounded-full h-2">
                  <div 
                    className="bg-gradient-cyber h-2 rounded-full transition-all duration-500"
                    style={{ width: `${scan.progress}%` }}
                  ></div>
                </div>
                <div className="mt-2 text-sm text-gray-400">
                  Progress: {scan.progress}%
                </div>
              </div>
            ))}
          </div>
        </motion.div>
      )}

      {/* Backend Connection Status */}
      <div className="text-center text-sm text-gray-400">
        <span className="inline-flex items-center space-x-2">
          <span className="w-2 h-2 bg-green-500 rounded-full animate-pulse"></span>
          <span>Connected to Backend (localhost:8080)</span>
        </span>
      </div>
    </div>
  );
}