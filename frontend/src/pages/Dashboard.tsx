import { motion } from 'framer-motion';
import { Shield, AlertTriangle, CheckCircle, Activity } from 'lucide-react';

const statsData = [
  { label: 'Total Scans', value: '1,234', change: '+12%', icon: Activity, color: 'cyan' },
  { label: 'Critical Findings', value: '23', change: '-8%', icon: AlertTriangle, color: 'pink' },
  { label: 'Assets Protected', value: '456', change: '+5%', icon: Shield, color: 'purple' },
  { label: 'Resolved Issues', value: '892', change: '+15%', icon: CheckCircle, color: 'blue' },
];

export default function Dashboard() {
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
                  <h3 className="text-3xl font-bold mb-2">{stat.value}</h3>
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
    </div>
  );
}