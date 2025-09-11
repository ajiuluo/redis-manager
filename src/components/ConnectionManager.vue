<template>
  <div class="connection-manager">
    <!-- 头部操作区 -->
    <div class="manager-header">
      <n-space justify="space-between" align="center">
        <span class="title">{{ $t('connection.title') }}</span>
        <n-space size="small">
          <n-button
            size="small"
            type="primary"
            @click="$emit('create')"
            :loading="loading"
          >
            <template #icon>
              <n-icon><Add16Regular /></n-icon>
            </template>
            {{ $t('common.new') }}
          </n-button>
          <n-button
            size="small"
            @click="$emit('refresh')"
            :loading="loading"
          >
            <template #icon>
              <n-icon><ArrowSync16Regular /></n-icon>
            </template>
            {{ $t('common.refresh') }}
          </n-button>
        </n-space>
      </n-space>
    </div>

    <!-- 连接列表 -->
    <div class="connection-list">
      <n-empty
        v-if="!connections.length && !loading"
        :description="$t('connection.noConnections')"
        size="small"
      >
        <template #icon>
          <n-icon size="48"><Database20Regular /></n-icon>
        </template>
        <template #extra>
          <n-button size="small" @click="$emit('create')">
            {{ $t('connection.createFirstConnection') }}
          </n-button>
        </template>
      </n-empty>

      <n-spin v-else-if="loading" size="small">
        <div class="loading-placeholder"></div>
      </n-spin>

      <div v-else class="connection-items">
        <n-collapse 
          :accordion="true" 
          v-model:expanded-names="expandedNames"
          @update:expanded-names="handleExpandedChange"
        >
          <n-collapse-item
            v-for="connection in connections"
            :key="connection.id"
            :name="connection.id"
          >
            <template #arrow>
              <n-icon> </n-icon>
            </template>
            <template #header>
              <div class="connection-header">
                <div class="connection-info">
                  <n-icon size="16" class="connection-icon">
                    <Database20Regular />
                  </n-icon>
                  <span class="connection-name">{{ getConnectionTitle(connection) }}</span>
                  <div class="connection-status">
                    <div :class="['status-light', getConnectionStatusClass(connection.id!)]"></div>
                  </div>
                </div>
                <div class="connection-actions" @click.stop>
                  <n-button
                    size="tiny"
                    type="primary"
                    @click="$emit('update', connection)"
                  >
                    <template #icon>
                      <n-icon><Edit16Regular /></n-icon>
                    </template>
                  </n-button>
                  <n-button
                    size="tiny"
                    type="error"
                    @click="$emit('delete', connection.id!)"
                  >
                    <template #icon>
                      <n-icon><Delete16Regular /></n-icon>
                    </template>
                  </n-button>
                </div>
              </div>
            </template>
            
            <!-- 连接内容 -->
            <ConnectionItem
              :connection="connection"
              :is-expanded="expandedNames.includes(connection.id!)"
              @update="$emit('update', $event)"
              @delete="$emit('delete', $event)"
              @select-key="$emit('select-key', $event)"
              @connection-status="handleConnectionStatus"
            />
          </n-collapse-item>
        </n-collapse>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import {
  Add16Regular,
  ArrowSync16Regular,
  Database20Regular,
  Edit16Regular,
  Delete16Regular
} from '@vicons/fluent'
import ConnectionItem from './ConnectionItem.vue'
import type { Connection } from '../types/connection'

interface Props {
  connections: Connection[]
  loading?: boolean
}

withDefaults(defineProps<Props>(), {
  loading: false
})

defineEmits<{
  create: []
  update: [connection: Connection]
  delete: [id: number]
  'select-key': [data: { id: number; db: number; key: string }]
  refresh: []
}>()

// 手风琴状态管理
const expandedNames = ref<(string | number)[]>([])

// 连接状态管理
const connectionStates = ref<Record<number, { connected: boolean; connecting: boolean }>>({})

const handleExpandedChange = (names: (string | number)[]) => {
  expandedNames.value = names
}

const handleConnectionStatus = (data: { id: number; connected: boolean; connecting: boolean }) => {
  connectionStates.value[data.id] = {
    connected: data.connected,
    connecting: data.connecting
  }
}

const getConnectionStatusClass = (connectionId: number) => {
  const state = connectionStates.value[connectionId]
  if (!state) return 'status-disconnected'
  
  if (state.connecting) return 'status-connecting'
  if (state.connected) return 'status-connected'
  return 'status-disconnected'
}

const getConnectionTitle = (connection: Connection) => {
  return connection.connectionName || `${connection.host}:${connection.port}`
}
</script>

<style scoped>
.connection-manager {
  height: 100%;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.manager-header {
  padding: 8px;
  border-bottom: 1px solid var(--n-border-color);
  background-color: var(--n-card-color);
  border-radius: 6px;
}

.title {
  font-weight: 600;
  font-size: 14px;
  color: var(--n-text-color-1);
}

.connection-list {
  flex: 1;
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.loading-placeholder {
  height: 200px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.connection-items {
  flex: 1;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 0; /* 移除gap，因为折叠面板有自己的间距 */
}

/* 连接头部样式 */
.connection-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  width: 100%;
  padding: 8px 0px;
}

.connection-info {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 1;
}

.connection-status {
  display: flex;
  align-items: center;
}

.status-light {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  transition: all 0.3s ease;
  box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.3);
}

.status-connected {
  background-color: #52c41a;
  box-shadow: 0 0 0 2px rgba(82, 196, 26, 0.3), 0 0 8px rgba(82, 196, 26, 0.6);
  animation: pulse-connected 2s infinite;
}

.status-disconnected {
  background-color: #d9d9d9;
  box-shadow: 0 0 0 2px rgba(217, 217, 217, 0.3);
}

.status-connecting {
  background-color: #1890ff;
  box-shadow: 0 0 0 2px rgba(24, 144, 255, 0.3), 0 0 8px rgba(24, 144, 255, 0.6);
  animation: pulse-connecting 1s infinite;
}

@keyframes pulse-connected {
  0% {
    box-shadow: 0 0 0 2px rgba(82, 196, 26, 0.3), 0 0 8px rgba(82, 196, 26, 0.6);
  }
  50% {
    box-shadow: 0 0 0 4px rgba(82, 196, 26, 0.2), 0 0 12px rgba(82, 196, 26, 0.4);
  }
  100% {
    box-shadow: 0 0 0 2px rgba(82, 196, 26, 0.3), 0 0 8px rgba(82, 196, 26, 0.6);
  }
}

@keyframes pulse-connecting {
  0% {
    box-shadow: 0 0 0 2px rgba(24, 144, 255, 0.3), 0 0 8px rgba(24, 144, 255, 0.6);
  }
  50% {
    box-shadow: 0 0 0 6px rgba(24, 144, 255, 0.1), 0 0 16px rgba(24, 144, 255, 0.3);
  }
  100% {
    box-shadow: 0 0 0 2px rgba(24, 144, 255, 0.3), 0 0 8px rgba(24, 144, 255, 0.6);
  }
}

.connection-icon {
  color: var(--n-primary-color);
}

.connection-name {
  font-weight: 500;
  color: var(--n-text-color-1);
  font-size: 14px;
}

.connection-actions {
  display: flex;
  gap: 4px;
}

/* 滚动条样式 */
.connection-items::-webkit-scrollbar {
  width: 6px;
}

.connection-items::-webkit-scrollbar-track {
  background: transparent;
}

.connection-items::-webkit-scrollbar-thumb {
  background-color: var(--n-scrollbar-color);
  border-radius: 3px;
}

.connection-items::-webkit-scrollbar-thumb:hover {
  background-color: var(--n-scrollbar-color-hover);
}
</style>