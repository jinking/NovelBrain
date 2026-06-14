import { create } from 'zustand';
import { Book, SplitResult, ExtractionProgress } from '../types';

interface BookState {
  // 状态
  books: Book[];
  currentBook: Book | null;
  splitResult: SplitResult | null;
  extractionProgress: ExtractionProgress | null;
  isImporting: boolean;
  isExtracting: boolean;
  error: string | null;

  // Actions
  setBooks: (books: Book[]) => void;
  setCurrentBook: (book: Book | null) => void;
  setSplitResult: (result: SplitResult | null) => void;
  setExtractionProgress: (progress: ExtractionProgress | null) => void;
  setImporting: (isImporting: boolean) => void;
  setExtracting: (isExtracting: boolean) => void;
  setError: (error: string | null) => void;
  addBook: (book: Book) => void;
  updateBook: (id: string, updates: Partial<Book>) => void;
}

export const useBookStore = create<BookState>((set) => ({
  books: [],
  currentBook: null,
  splitResult: null,
  extractionProgress: null,
  isImporting: false,
  isExtracting: false,
  error: null,

  setBooks: (books) => set({ books }),
  setCurrentBook: (book) => set({ currentBook: book }),
  setSplitResult: (result) => set({ splitResult: result }),
  setExtractionProgress: (progress) => set({ extractionProgress: progress }),
  setImporting: (isImporting) => set({ isImporting }),
  setExtracting: (isExtracting) => set({ isExtracting }),
  setError: (error) => set({ error }),
  addBook: (book) => set((state) => ({ books: [...state.books, book] })),
  updateBook: (id, updates) => set((state) => ({
    books: state.books.map(b => b.id === id ? { ...b, ...updates } : b),
  })),
}));
