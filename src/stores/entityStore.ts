import { create } from 'zustand';
import { Entity, EntityAttribute, BookEvent } from '../types';

interface EntityState {
  entities: Entity[];
  selectedEntity: Entity | null;
  entityAttributes: EntityAttribute[];
  entityEvents: BookEvent[];
  typeFilter: string;
  searchQuery: string;
  isLoading: boolean;

  setEntities: (entities: Entity[]) => void;
  setSelectedEntity: (entity: Entity | null) => void;
  setEntityAttributes: (attrs: EntityAttribute[]) => void;
  setEntityEvents: (events: BookEvent[]) => void;
  setTypeFilter: (filter: string) => void;
  setSearchQuery: (query: string) => void;
  setLoading: (loading: boolean) => void;
}

export const useEntityStore = create<EntityState>((set) => ({
  entities: [],
  selectedEntity: null,
  entityAttributes: [],
  entityEvents: [],
  typeFilter: 'all',
  searchQuery: '',
  isLoading: false,

  setEntities: (entities) => set({ entities }),
  setSelectedEntity: (entity) => set({ selectedEntity: entity }),
  setEntityAttributes: (attrs) => set({ entityAttributes: attrs }),
  setEntityEvents: (events) => set({ entityEvents: events }),
  setTypeFilter: (filter) => set({ typeFilter: filter }),
  setSearchQuery: (query) => set({ searchQuery: query }),
  setLoading: (loading) => set({ isLoading: loading }),
}));
