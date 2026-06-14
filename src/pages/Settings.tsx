import { useState, useEffect } from 'react';
import { Save, Plug, Loader2, CheckCircle2, AlertCircle } from 'lucide-react';
import { getLLMConfig, setLLMConfig, testLLMConnection } from '../hooks/useIPC';
import { LLMConfig } from '../types';

const providers = [
  { value: 'deepseek', label: 'DeepSeek' },
  { value: 'openai', label: 'OpenAI' },
  { value: 'ollama', label: 'Ollama' },
];

const defaultConfig: LLMConfig = {
  provider: 'deepseek',
  base_url: 'https://api.deepseek.com',
  api_key: '',
  model: 'deepseek-chat',
  max_concurrent: 3,
  timeout_secs: 60,
  max_retries: 3,
};

export default function Settings() {
  const [config, setConfig] = useState<LLMConfig>(defaultConfig);
  const [saving, setSaving] = useState(false);
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<{ success: boolean; message: string } | null>(null);
  const [saveResult, setSaveResult] = useState<{ success: boolean; message: string } | null>(null);

  useEffect(() => {
    loadConfig();
  }, []);

  async function loadConfig() {
    try {
      const result = await getLLMConfig();
      if (result) {
        setConfig(result as LLMConfig);
      }
    } catch {
      // 使用默认配置
    }
  }

  async function handleSave() {
    setSaving(true);
    setSaveResult(null);
    try {
      await setLLMConfig(config);
      setSaveResult({ success: true, message: '配置已保存' });
    } catch (err) {
      setSaveResult({ success: false, message: `保存失败: ${err}` });
    } finally {
      setSaving(false);
    }
  }

  async function handleTest() {
    setTesting(true);
    setTestResult(null);
    try {
      const result = await testLLMConnection();
      setTestResult({ success: true, message: result || '连接成功' });
    } catch (err) {
      setTestResult({ success: false, message: `连接失败: ${err}` });
    } finally {
      setTesting(false);
    }
  }

  function updateConfig(key: keyof LLMConfig, value: string | number) {
    setConfig((prev) => ({ ...prev, [key]: value }));
    setSaveResult(null);
    setTestResult(null);
  }

  return (
    <div className="p-8 h-full bg-slate-900">
      <h2 className="text-2xl font-bold text-white mb-8">设置</h2>

      <div className="max-w-xl space-y-6">
        {/* Provider */}
        <div className="space-y-2">
          <label className="text-sm font-medium text-slate-300">LLM Provider</label>
          <select
            value={config.provider}
            onChange={(e) => updateConfig('provider', e.target.value)}
            className="w-full px-3 py-2 bg-slate-800 border border-slate-700 rounded-lg text-white text-sm focus:outline-none focus:ring-2 focus:ring-emerald-500/50 focus:border-emerald-500"
          >
            {providers.map((p) => (
              <option key={p.value} value={p.value}>{p.label}</option>
            ))}
          </select>
        </div>

        {/* Base URL */}
        <div className="space-y-2">
          <label className="text-sm font-medium text-slate-300">Base URL</label>
          <input
            type="text"
            value={config.base_url}
            onChange={(e) => updateConfig('base_url', e.target.value)}
            placeholder="https://api.deepseek.com"
            className="w-full px-3 py-2 bg-slate-800 border border-slate-700 rounded-lg text-white text-sm placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-emerald-500/50 focus:border-emerald-500"
          />
        </div>

        {/* API Key */}
        <div className="space-y-2">
          <label className="text-sm font-medium text-slate-300">API Key</label>
          <input
            type="password"
            value={config.api_key}
            onChange={(e) => updateConfig('api_key', e.target.value)}
            placeholder="sk-..."
            className="w-full px-3 py-2 bg-slate-800 border border-slate-700 rounded-lg text-white text-sm placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-emerald-500/50 focus:border-emerald-500"
          />
        </div>

        {/* Model */}
        <div className="space-y-2">
          <label className="text-sm font-medium text-slate-300">Model</label>
          <input
            type="text"
            value={config.model}
            onChange={(e) => updateConfig('model', e.target.value)}
            placeholder="deepseek-chat"
            className="w-full px-3 py-2 bg-slate-800 border border-slate-700 rounded-lg text-white text-sm placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-emerald-500/50 focus:border-emerald-500"
          />
        </div>

        {/* 并发数 */}
        <div className="space-y-2">
          <label className="text-sm font-medium text-slate-300">最大并发数</label>
          <input
            type="number"
            min={1}
            max={20}
            value={config.max_concurrent}
            onChange={(e) => updateConfig('max_concurrent', parseInt(e.target.value) || 1)}
            className="w-full px-3 py-2 bg-slate-800 border border-slate-700 rounded-lg text-white text-sm focus:outline-none focus:ring-2 focus:ring-emerald-500/50 focus:border-emerald-500"
          />
          <p className="text-xs text-slate-500">建议 3-5，过大可能触发限流</p>
        </div>

        {/* 超时时间 */}
        <div className="space-y-2">
          <label className="text-sm font-medium text-slate-300">超时时间（秒）</label>
          <input
            type="number"
            min={10}
            max={300}
            value={config.timeout_secs}
            onChange={(e) => updateConfig('timeout_secs', parseInt(e.target.value) || 60)}
            className="w-full px-3 py-2 bg-slate-800 border border-slate-700 rounded-lg text-white text-sm focus:outline-none focus:ring-2 focus:ring-emerald-500/50 focus:border-emerald-500"
          />
        </div>

        {/* 重试次数 */}
        <div className="space-y-2">
          <label className="text-sm font-medium text-slate-300">最大重试次数</label>
          <input
            type="number"
            min={0}
            max={10}
            value={config.max_retries}
            onChange={(e) => updateConfig('max_retries', parseInt(e.target.value) || 3)}
            className="w-full px-3 py-2 bg-slate-800 border border-slate-700 rounded-lg text-white text-sm focus:outline-none focus:ring-2 focus:ring-emerald-500/50 focus:border-emerald-500"
          />
        </div>

        {/* 操作按钮 */}
        <div className="flex gap-3 pt-4">
          <button
            onClick={handleSave}
            disabled={saving}
            className="flex items-center gap-2 px-5 py-2.5 bg-emerald-600 hover:bg-emerald-500 disabled:bg-emerald-800 text-white rounded-lg transition-colors font-medium text-sm"
          >
            {saving ? <Loader2 className="w-4 h-4 animate-spin" /> : <Save className="w-4 h-4" />}
            保存配置
          </button>
          <button
            onClick={handleTest}
            disabled={testing}
            className="flex items-center gap-2 px-5 py-2.5 bg-slate-700 hover:bg-slate-600 disabled:bg-slate-800 text-white rounded-lg transition-colors text-sm"
          >
            {testing ? <Loader2 className="w-4 h-4 animate-spin" /> : <Plug className="w-4 h-4" />}
            测试连接
          </button>
        </div>

        {/* 结果提示 */}
        {saveResult && (
          <div className={`flex items-center gap-2 p-3 rounded-lg text-sm ${
            saveResult.success ? 'bg-emerald-500/10 text-emerald-400' : 'bg-red-500/10 text-red-400'
          }`}>
            {saveResult.success ? <CheckCircle2 className="w-4 h-4" /> : <AlertCircle className="w-4 h-4" />}
            {saveResult.message}
          </div>
        )}

        {testResult && (
          <div className={`flex items-center gap-2 p-3 rounded-lg text-sm ${
            testResult.success ? 'bg-emerald-500/10 text-emerald-400' : 'bg-red-500/10 text-red-400'
          }`}>
            {testResult.success ? <CheckCircle2 className="w-4 h-4" /> : <AlertCircle className="w-4 h-4" />}
            {testResult.message}
          </div>
        )}
      </div>
    </div>
  );
}
