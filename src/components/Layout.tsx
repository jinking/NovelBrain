import { ReactNode } from 'react';
import { NavLink, useLocation } from 'react-router-dom';
import { BookOpen, Users, Clock, Library, Settings, BookMarked } from 'lucide-react';
import { useBookStore } from '../stores/bookStore';

interface LayoutProps {
  children: ReactNode;
}

export default function Layout({ children }: LayoutProps) {
  const location = useLocation();
  const { currentBook } = useBookStore();

  // 基本导航项（始终可见）
  const mainNavItems = [
    { path: '/', label: '书架', icon: Library },
  ];

  // 书籍相关导航项（需要选中书籍后才显示）
  const bookNavItems = currentBook
    ? [
        { path: `/entities/${currentBook.id}`, label: '人物', icon: Users },
        { path: `/timeline/${currentBook.id}`, label: '时间线', icon: Clock },
        { path: `/reader/${currentBook.id}`, label: '阅读器', icon: BookMarked },
      ]
    : [];

  // 底部导航
  const bottomNavItems = [
    { path: '/settings', label: '设置', icon: Settings },
  ];

  function isActive(path: string): boolean {
    if (path === '/') return location.pathname === '/';
    return location.pathname.startsWith(path);
  }

  return (
    <div className="flex h-screen bg-slate-900">
      {/* 侧边栏 */}
      <aside className="w-64 bg-slate-800 border-r border-slate-700 flex flex-col">
        {/* Logo */}
        <div className="p-4 border-b border-slate-700">
          <h1 className="text-lg font-bold text-white flex items-center gap-2">
            <BookOpen className="w-5 h-5 text-emerald-400" />
            <span>书脑 <span className="text-emerald-400">BookBrain</span></span>
          </h1>
        </div>

        {/* 主导航 */}
        <nav className="flex-1 p-3 space-y-1">
          {mainNavItems.map((item) => {
            const Icon = item.icon;
            const active = isActive(item.path);
            return (
              <NavLink
                key={item.path}
                to={item.path}
                className={`flex items-center gap-3 px-3 py-2 rounded-lg transition-colors text-sm ${
                  active
                    ? 'bg-emerald-600/20 text-emerald-400'
                    : 'text-slate-400 hover:bg-slate-700 hover:text-white'
                }`}
              >
                <Icon className="w-4 h-4" />
                <span>{item.label}</span>
              </NavLink>
            );
          })}

          {/* 书籍相关导航 */}
          {bookNavItems.length > 0 && (
            <>
              <div className="pt-4 pb-1 px-3">
                <p className="text-xs text-slate-500 font-medium uppercase tracking-wider">
                  当前书籍
                </p>
              </div>
              {bookNavItems.map((item) => {
                const Icon = item.icon;
                const active = isActive(item.path);
                return (
                  <NavLink
                    key={item.path}
                    to={item.path}
                    className={`flex items-center gap-3 px-3 py-2 rounded-lg transition-colors text-sm ${
                      active
                        ? 'bg-emerald-600/20 text-emerald-400'
                        : 'text-slate-400 hover:bg-slate-700 hover:text-white'
                    }`}
                  >
                    <Icon className="w-4 h-4" />
                    <span>{item.label}</span>
                  </NavLink>
                );
              })}
            </>
          )}
        </nav>

        {/* 底部区域 */}
        <div className="border-t border-slate-700 p-3 space-y-1">
          {bottomNavItems.map((item) => {
            const Icon = item.icon;
            const active = isActive(item.path);
            return (
              <NavLink
                key={item.path}
                to={item.path}
                className={`flex items-center gap-3 px-3 py-2 rounded-lg transition-colors text-sm ${
                  active
                    ? 'bg-emerald-600/20 text-emerald-400'
                    : 'text-slate-400 hover:bg-slate-700 hover:text-white'
                }`}
              >
                <Icon className="w-4 h-4" />
                <span>{item.label}</span>
              </NavLink>
            );
          })}

          {/* 当前书籍名称 */}
          {currentBook && (
            <div className="mt-3 px-3 py-2 bg-slate-700/50 rounded-lg">
              <p className="text-xs text-slate-500">已选中</p>
              <p className="text-sm text-slate-300 truncate">{currentBook.title}</p>
            </div>
          )}
        </div>
      </aside>

      {/* 主内容区 */}
      <main className="flex-1 overflow-auto">
        {children}
      </main>
    </div>
  );
}
