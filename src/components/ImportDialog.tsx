import { useState } from 'react';
import { X, Upload, FileText, Loader2, CheckCircle2, AlertTriangle } from 'lucide-react';
import { open } from '@tauri-apps/plugin-dialog';
import { importBook } from '../hooks/useIPC';
import { useBookStore } from '../stores/bookStore';
import { Book, SplitResult } from '../types';
import ChapterSplitConfirm from './ChapterSplitConfirm';

interface ImportDialogProps {
  onClose: () => void;
  onSuccess: () => void;
}

type ImportStep = 'select' | 'importing' | 'split_confirm' | 'done' | 'error';

export default function ImportDialog({ onClose, onSuccess }: ImportDialogProps) {
  const [step, setStep] = useState<ImportStep>('select');
  const [filePath, setFilePath] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string>('');
  const { setSplitResult, splitResult, addBook } = useBookStore();
  const [importedBook, setImportedBook] = useState<Book | null>(null);

  async function handleSelectFile() {
    try {
      const selected = await open({
        multiple: false,
        filters: [
          { name: '小说文件', extensions: ['txt', 'epub'] },
        ],
      });

      if (selected) {
        setFilePath(selected as string);
        handleImport(selected as string);
      }
    } catch (err) {
      setErrorMsg(`选择文件失败: ${err}`);
      setStep('error');
    }
  }

  async function handleImport(path: string) {
    setStep('importing');
    try {
      const result = await importBook(path);
      // result 应包含 book 和 split_result
      const book = result.book as Book;
      const split = result.split_result as SplitResult;

      setImportedBook(book);
      setSplitResult(split);
      addBook(book);

      if (split.quality === 'High') {
        setStep('done');
      } else {
        setStep('split_confirm');
      }
    } catch (err) {
      setErrorMsg(`导入失败: ${err}`);
      setStep('error');
    }
  }

  function handleSplitConfirmed() {
    setStep('done');
  }

  function handleDone() {
    setSplitResult(null);
    onSuccess();
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm">
      <div className="bg-slate-800 rounded-xl shadow-2xl w-full max-w-lg mx-4 overflow-hidden">
        {/* 头部 */}
        <div className="flex items-center justify-between px-6 py-4 border-b border-slate-700">
          <h3 className="text-lg font-semibold text-white">导入书籍</h3>
          <button
            onClick={onClose}
            className="p-1 rounded-lg hover:bg-slate-700 text-slate-400 hover:text-white transition-colors"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* 内容 */}
        <div className="p-6">
          {step === 'select' && (
            <div className="flex flex-col items-center py-8">
              <div className="w-16 h-16 rounded-full bg-slate-700 flex items-center justify-center mb-4">
                <Upload className="w-8 h-8 text-emerald-400" />
              </div>
              <p className="text-sm text-slate-400 mb-6 text-center">
                选择 .txt 或 .epub 格式的小说文件
              </p>
              <button
                onClick={handleSelectFile}
                className="px-6 py-2.5 bg-emerald-600 hover:bg-emerald-500 text-white rounded-lg transition-colors font-medium"
              >
                选择文件
              </button>
            </div>
          )}

          {step === 'importing' && (
            <div className="flex flex-col items-center py-8">
              <Loader2 className="w-10 h-10 text-emerald-400 animate-spin mb-4" />
              <p className="text-sm text-white font-medium mb-1">正在导入并切分章节...</p>
              {filePath && (
                <p className="text-xs text-slate-500 flex items-center gap-1">
                  <FileText className="w-3 h-3" />
                  {filePath.split('/').pop()}
                </p>
              )}
            </div>
          )}

          {step === 'split_confirm' && splitResult && importedBook && (
            <ChapterSplitConfirm
              splitResult={splitResult}
              bookId={importedBook.id}
              onConfirm={handleSplitConfirmed}
            />
          )}

          {step === 'done' && (
            <div className="flex flex-col items-center py-8">
              <CheckCircle2 className="w-12 h-12 text-emerald-400 mb-4" />
              <p className="text-sm text-white font-medium mb-1">导入成功!</p>
              {importedBook && (
                <p className="text-xs text-slate-400">
                  《{importedBook.title}》已添加到书架
                </p>
              )}
              <button
                onClick={handleDone}
                className="mt-6 px-6 py-2 bg-emerald-600 hover:bg-emerald-500 text-white rounded-lg transition-colors font-medium"
              >
                完成
              </button>
            </div>
          )}

          {step === 'error' && (
            <div className="flex flex-col items-center py-8">
              <AlertTriangle className="w-12 h-12 text-red-400 mb-4" />
              <p className="text-sm text-red-300 font-medium mb-1">导入失败</p>
              <p className="text-xs text-slate-400 text-center max-w-sm">{errorMsg}</p>
              <button
                onClick={() => setStep('select')}
                className="mt-6 px-6 py-2 bg-slate-700 hover:bg-slate-600 text-white rounded-lg transition-colors"
              >
                重新选择
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
