import { useEffect } from 'react';
import { useParams } from 'react-router-dom';
import { Users, Loader2 } from 'lucide-react';
import { useEntityStore } from '../stores/entityStore';
import { getEntities, getEntityDetail } from '../hooks/useIPC';
import { Entity, EntityAttribute, BookEvent } from '../types';
import EntityList from '../components/entity/EntityList';
import EntityCard from '../components/entity/EntityCard';

export default function EntityPage() {
  const { bookId } = useParams<{ bookId: string }>();
  const {
    entities,
    selectedEntity,
    entityAttributes,
    entityEvents,
    isLoading,
    setEntities,
    setSelectedEntity,
    setEntityAttributes,
    setEntityEvents,
    setLoading,
  } = useEntityStore();

  // 加载实体列表
  useEffect(() => {
    if (!bookId) return;
    loadEntities();
  }, [bookId]);

  async function loadEntities() {
    if (!bookId) return;
    try {
      setLoading(true);
      const result = await getEntities(bookId);
      setEntities(result as Entity[]);
    } catch {
      // 后端未就绪时使用空数据
      setEntities([]);
    } finally {
      setLoading(false);
    }
  }

  // 选中实体时加载详情
  async function handleSelectEntity(entity: Entity) {
    setSelectedEntity(entity);
    try {
      const detail = await getEntityDetail(entity.id);
      if (detail) {
        setEntityAttributes((detail.attributes || []) as EntityAttribute[]);
        setEntityEvents((detail.events || []) as BookEvent[]);
      }
    } catch {
      setEntityAttributes([]);
      setEntityEvents([]);
    }
  }

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-full bg-slate-900">
        <Loader2 className="w-8 h-8 text-emerald-400 animate-spin" />
      </div>
    );
  }

  return (
    <div className="flex h-full bg-slate-900">
      {/* 左侧列表 */}
      <div className="w-72 border-r border-slate-700 overflow-hidden flex flex-col">
        <EntityList
          entities={entities}
          selectedId={selectedEntity?.id || null}
          onSelect={handleSelectEntity}
        />
      </div>

      {/* 右侧详情 */}
      <div className="flex-1 overflow-y-auto p-6">
        {selectedEntity ? (
          <EntityCard
            entity={selectedEntity}
            attributes={entityAttributes}
            events={entityEvents}
          />
        ) : (
          <EmptyState />
        )}
      </div>
    </div>
  );
}

function EmptyState() {
  return (
    <div className="flex flex-col items-center justify-center h-full text-center">
      <Users className="w-16 h-16 text-slate-600 mb-4" />
      <h3 className="text-lg font-medium text-slate-400 mb-2">选择一个实体查看详情</h3>
      <p className="text-sm text-slate-500 max-w-sm">
        从左侧列表选择一个人物、地点或其他实体，查看完整档案卡。
      </p>
    </div>
  );
}
