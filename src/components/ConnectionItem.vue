<template>
  <div class="connection-item-content">
    <!-- 数据库选择和操作 -->
    <div class="database-selector">
      <n-space justify="space-between" align="center">
        <n-select
          v-model:value="selectedDatabase"
          :options="databaseOptions"
          placeholder="选择数据库"
          style="width: 150px"
          @update:value="handleDatabaseChange"
          :disabled="!isConnected"
        />
        <n-button
          type="info"
          size="small"
          @click="handleAddKey"
          :disabled="!isConnected || selectedDatabase === null"
        >
          新增键值
        </n-button>
      </n-space>
    </div>

    <!-- 搜索框 -->
    <div class="search-container">
      <n-input
        v-model:value="searchPattern"
        placeholder="搜索键（支持通配符）"
        @update:value="handleSearch"
        :disabled="!isConnected"
      >
        <template #prefix>
          <n-icon><Search16Regular /></n-icon>
        </template>
        <template #suffix>
          <n-button
            size="tiny"
            @click="refreshKeys"
            :loading="keysLoading"
            :disabled="!isConnected"
          >
            <template #icon>
              <n-icon><ArrowSync16Regular /></n-icon>
            </template>
          </n-button>
        </template>
      </n-input>
    </div>

    <!-- 键列表 -->
    <div class="keys-container">
      <n-empty
        v-if="!keys.length && !keysLoading"
        description="暂无键"
        size="small"
      />
      <n-spin v-else-if="keysLoading" size="small">
        <div class="keys-loading"></div>
      </n-spin>
      <n-tree
        v-else
        class="keys-tree"
        :data="keysTreeData"
        :show-line="true"
        :selectable="true"
        :expand-on-click="false"
        :node-props="keyNodeProps"
        :pattern="searchPattern"
        :show-irrelevant-nodes="false"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, reactive } from 'vue'
import { useMessage, useDialog } from 'naive-ui'
import {
  Database20Regular,
  Edit16Regular,
  Delete16Regular,
  Search16Regular,
  ArrowSync16Regular
} from '@vicons/fluent'
import type { Connection } from '../types/connection'
import redisApi from '../api/redis'

interface Props {
  connection: Connection
  isExpanded?: boolean
}

const props = defineProps<Props>()

const emit = defineEmits<{
  update: [connection: Connection]
  delete: [id: number]
  'select-key': [data: { id: number; db: number; key: string }]
  'connection-status': [data: { id: number; connected: boolean; connecting: boolean }]
}>()

const message = useMessage()
const dialog = useDialog()

// 状态管理
const isConnected = ref(false)
const connecting = ref(false)
const selectedDatabase = ref<number | null>(0)
const searchPattern = ref('')
const keysLoading = ref(false)
const keys = reactive<string[]>([])
const dbKeysCount = ref<Record<number, number>>({})
const treeData = ref<any[]>([])

// 计算属性
const databaseOptions = computed(() => 
  Array.from({ length: 16 }, (_, i) => ({
    label: `DB ${i}${dbKeysCount.value[i] ? ` (${dbKeysCount.value[i]})` : ''}`,
    value: i
  }))
)

// 计算属性 
const keysTreeData = computed(() => {
  if (!searchPattern.value) {
    return treeData.value
  }
  
  // 搜索逻辑：过滤树状数据
  const filterTree = (nodes: any[]): any[] => {
    return nodes.filter(node => {
      if (node.type === 'key') {
        return node.key.toLowerCase().includes(searchPattern.value.toLowerCase())
      }
      if (node.children) {
        const filteredChildren = filterTree(node.children)
        if (filteredChildren.length > 0) {
          return true
        }
      }
      return false
    }).map(node => {
      if (node.children) {
        return {
          ...node,
          children: filterTree(node.children)
        }
      }
      return node
    })
  }
  
  return filterTree(treeData.value)
})

// 事件处理
const loadKeys = async () => {
  if (!props.connection.id || !isConnected.value || selectedDatabase.value === null) return
  
  keysLoading.value = true
  try {
    const apiTreeData = await redisApi.keysTree(props.connection.id, selectedDatabase.value)
    treeData.value = apiTreeData
    
    const extractKeys = (nodes: any[]): string[] => {
      const allKeys: string[] = []
      nodes.forEach(node => {
        if (node.type === 'key') {
          allKeys.push(node.key)
        }
        if (node.children && node.children.length > 0) {
          allKeys.push(...extractKeys(node.children))
        }
      })
      return allKeys
    }
    
    const flatKeys = extractKeys(apiTreeData)
    keys.splice(0, keys.length, ...flatKeys)
  } catch (error) {
    message.error('加载键列表失败')
    console.error('加载键失败:', error)
    treeData.value = []
  } finally {
    keysLoading.value = false
  }
}

const loadCurrentDbKeysCount = async () => {
  if (!props.connection.id || !isConnected.value || selectedDatabase.value === null) return
  
  try {
    const count = await redisApi.getDbSize(props.connection.id, selectedDatabase.value)
    dbKeysCount.value = { ...dbKeysCount.value, [selectedDatabase.value]: count }
  } catch (error) {
    console.error('获取数据库键数量失败:', error)
    dbKeysCount.value = { ...dbKeysCount.value, [selectedDatabase.value]: 0 }
  }
}

const loadAllDbKeysCount = async () => {
  if (!props.connection.id || !isConnected.value) return
  
  try {
    // 批量获取所有16个数据库的键数量
    const counts: Record<number, number> = {}
    const promises = Array.from({ length: 16 }, async (_, i) => {
      try {
        const count = await redisApi.getDbSize(props.connection.id!, i)
        counts[i] = count
      } catch (error) {
        console.error(`获取数据库 ${i} 键数量失败:`, error)
        counts[i] = 0
      }
    })
    
    await Promise.all(promises)
    dbKeysCount.value = counts
  } catch (error) {
    console.error('批量获取数据库键数量失败:', error)
  }
}

const autoConnect = async () => {
  if (!props.connection.id || isConnected.value || connecting.value) {
    return
  }
  
  connecting.value = true
  
  try {
    // 测试连接
    await redisApi.testConnection(props.connection.id)
    isConnected.value = true
    message.success('自动连接成功')
    await loadKeys()
    await loadAllDbKeysCount()
  } catch (error) {
    console.error('连接失败:', error)
    message.error('自动连接失败')
  } finally {
    connecting.value = false
  }
}

// 监听展开状态变化，在展开时自动连接
watch(() => props.isExpanded, async (newExpanded, oldExpanded) => {
  if (newExpanded && !isConnected.value && !connecting.value) {
    await autoConnect()
  }
}, { immediate: true })

// 监听连接状态变化，通知父组件
watch([isConnected, connecting], ([connected, isConnecting]) => {
  if (props.connection.id) {
    emit('connection-status', {
      id: props.connection.id,
      connected,
      connecting: isConnecting
    })
  }
}, { immediate: true })

const toggleConnection = async () => {
  if (!props.connection.id) return
  
  connecting.value = true
  try {
    if (isConnected.value) {
      // 断开连接
      await redisApi.closeConnection(props.connection.id)
      isConnected.value = false
      keys.splice(0)
      message.success('连接已断开')
    } else {
      // 建立连接
      await redisApi.testConnection(props.connection.id)
      isConnected.value = true
      message.success('连接成功')
      await loadKeys()
      await loadAllDbKeysCount()
    }
  } catch (error) {
    message.error(isConnected.value ? '断开连接失败' : '连接失败')
    console.error('连接操作失败:', error)
  } finally {
    connecting.value = false
  }
}

const handleDatabaseChange = async () => {
  if (!isConnected.value) return
  await loadKeys()
  await loadCurrentDbKeysCount()
}

const handleSearch = () => {
  // 搜索逻辑在 computed 中处理
}

const handleAddKey = () => {
  message.info('新增键值功能开发中...')
}

const refreshKeys = async () => {
  await loadKeys()
  await loadAllDbKeysCount()
}

const keyNodeProps = (info: { option: any }) => ({
  onClick() {
    // 兼容新的数据结构（type === 'key'）和旧的数据结构（isLeaf === true）
    const isLeafNode = info.option.type === 'key' || info.option.isLeaf === true
    if (isLeafNode && props.connection.id && selectedDatabase.value !== null) {
      emit('select-key', {
        id: props.connection.id,
        db: selectedDatabase.value,
        key: info.option.key
      })
    }
  }
})

// 监听器
watch(() => props.connection, () => {
  isConnected.value = false
  keys.splice(0)
  treeData.value = []
  dbKeysCount.value = {}
}, { deep: true })
</script>

<style scoped>
.connection-item-content {
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.database-selector {
  padding-bottom: 8px;
  border-bottom: 1px solid var(--n-border-color);
}

.search-container {
  /* 搜索容器样式 */
}

.keys-container {
  min-height: 200px;
  max-height: 400px;
  overflow-y: auto;
  overflow-x: hidden;
  position: relative;
}

.keys-loading {
  height: 200px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.keys-tree {
  font-size: 13px;
  height: auto;
  max-height: 380px;
  overflow-y: auto;
}

/* 树形控件样式 */
:deep(.n-tree) {
  max-height: 380px;
  overflow-y: auto !important;
  overflow-x: hidden;
}

:deep(.n-tree-node-content) {
  padding: 4px 8px;
}

:deep(.n-tree-node-content:hover) {
  background-color: var(--n-item-color-hover);
}

:deep(.n-tree-node--selected .n-tree-node-content) {
  background-color: var(--n-item-color-active);
}

/* 确保树形控件内部滚动 */
:deep(.n-tree .n-scrollbar) {
  max-height: 380px;
}

:deep(.n-tree .n-scrollbar-content) {
  max-height: 380px;
}

/* 滚动条样式 */
.keys-container::-webkit-scrollbar,
:deep(.n-tree)::-webkit-scrollbar,
:deep(.n-scrollbar-rail)::-webkit-scrollbar {
  width: 6px;
}

.keys-container::-webkit-scrollbar-track,
:deep(.n-tree)::-webkit-scrollbar-track,
:deep(.n-scrollbar-rail)::-webkit-scrollbar-track {
  background: transparent;
}

.keys-container::-webkit-scrollbar-thumb,
:deep(.n-tree)::-webkit-scrollbar-thumb,
:deep(.n-scrollbar-rail)::-webkit-scrollbar-thumb {
  background-color: var(--n-scrollbar-color);
  border-radius: 3px;
}

.keys-container::-webkit-scrollbar-thumb:hover,
:deep(.n-tree)::-webkit-scrollbar-thumb:hover,
:deep(.n-scrollbar-rail)::-webkit-scrollbar-thumb:hover {
  background-color: var(--n-scrollbar-color-hover);
}
</style>