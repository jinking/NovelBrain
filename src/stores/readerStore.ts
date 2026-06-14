import { create } from 'zustand';

interface ReaderState {
  currentChapter: number;
  totalChapters: number;
  chapterContent: string;
  chapterTitle: string | null;
  highlightText: string | null;
  readingProgress: Record<string, number>; // bookId -> lastChapter

  setCurrentChapter: (chapter: number) => void;
  setTotalChapters: (total: number) => void;
  setChapterContent: (content: string) => void;
  setChapterTitle: (title: string | null) => void;
  setHighlightText: (text: string | null) => void;
  updateReadingProgress: (bookId: string, chapter: number) => void;
}

export const useReaderStore = create<ReaderState>((set) => ({
  currentChapter: 1,
  totalChapters: 0,
  chapterContent: '',
  chapterTitle: null,
  highlightText: null,
  readingProgress: {},

  setCurrentChapter: (chapter) => set({ currentChapter: chapter }),
  setTotalChapters: (total) => set({ totalChapters: total }),
  setChapterContent: (content) => set({ chapterContent: content }),
  setChapterTitle: (title) => set({ chapterTitle: title }),
  setHighlightText: (text) => set({ highlightText: text }),
  updateReadingProgress: (bookId, chapter) =>
    set((state) => ({
      readingProgress: { ...state.readingProgress, [bookId]: chapter },
    })),
}));
