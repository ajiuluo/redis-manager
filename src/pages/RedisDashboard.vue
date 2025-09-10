<template>
  <MainLayout
    :header-buttons="headerButtons"
    :global-loading="globalLoading"
    :loading-text="loadingText"
  >
    <!-- 左侧连接列表 -->
    <template #sidebar>
      <ConnectionManager
        :connections="connections"
        :loading="connectionsLoading"
        @create="handleShowCreateDialog"
        @update="handleUpdateConnection"
        @delete="handleDeleteConnection"
        @select-key="handleSelectKey"
        @refresh="handleRefreshConnections"
      />
    </template>

    <!-- 右侧键值编辑器 -->
    <template #content>
      <KeyValueEditor
        :key-data="selectedKeyData"
        :loading="keyDataLoading"
        @save="handleSaveKey"
        @delete="handleDeleteKey"
        @refresh="handleRefreshKey"
      />
    </template>
  </MainLayout>

  <!-- 连接创建/编辑对话框 -->
  <ConnectionDialog
    v-model:show="showConnectionDialog"
    :connection="currentEditingConnection"
    :mode="dialogMode"
    :loading="dialogLoading"
    @submit="handleConnectionSubmit"
  />
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted } from 'vue'
import { useMessage } from 'naive-ui'
import {
  Add20Regular,
  Settings16Regular,
  ContentView20Regular,
} from '@vicons/fluent'

// 组件导入
import MainLayout from '../components/MainLayout.vue'
import ConnectionManager from '../components/ConnectionManager.vue'
import KeyValueEditor from '../components/KeyValueEditor.vue'
import ConnectionDialog from '../components/ConnectionDialog.vue'

// API 导入
import connectionApi from '../api/connection'
import redisApi from '../api/redis'

// 类型导入
import type { Connection } from '../types/connection'

// 响应式状态
const message = useMessage()
const connections = reactive<Connection[]>([])
const selectedKeyData = ref<any>(null)
const currentEditingConnection = ref<Connection | null>(null)

// 加载状态
const globalLoading = ref(false)
const connectionsLoading = ref(false)
const keyDataLoading = ref(false)
const dialogLoading = ref(false)

// 对话框状态
const showConnectionDialog = ref(false)
const dialogMode = ref<'create' | 'edit'>('create')

// 其他状态
const loadingText = ref('加载中...')

// 计算属性
const headerButtons = computed(() => [
  {
    key: 'new-connection',
    label: '新建连接',
    icon: Add20Regular,
    type: 'info' as const,
    onClick: handleShowCreateDialog,
    disabled: dialogLoading.value,
    tooltip: '创建新的Redis连接',
  },
  {
    key: 'settings',
    label: '设置',
    icon: Settings16Regular,
    type: 'primary' as const,
    onClick: handleShowSettings,
    disabled: globalLoading.value,
    tooltip: '应用设置',
  },
  {
    key: 'about',
    label: '关于',
    icon: ContentView20Regular,
    type: 'primary' as const,
    onClick: handleShowAbout,
    disabled: globalLoading.value,
    tooltip: '关于Redis Manager',
  },
])

// ==================== 连接管理 ====================

const fetchConnections = async () => {
  connectionsLoading.value = true
  try {
    const result = await connectionApi.getConnections()
    connections.splice(0, connections.length, ...result)
  } catch (error) {
    message.error('获取连接列表失败')
    console.error('获取连接失败:', error)
  } finally {
    connectionsLoading.value = false
  }
}

const handleRefreshConnections = async () => {
  await fetchConnections()
}

const handleShowCreateDialog = () => {
  currentEditingConnection.value = null
  dialogMode.value = 'create'
  showConnectionDialog.value = true
}

const handleUpdateConnection = (connection: Connection) => {
  currentEditingConnection.value = connection
  dialogMode.value = 'edit'
  showConnectionDialog.value = true
}

const handleDeleteConnection = async (id: number) => {
  if (!id) return

  globalLoading.value = true
  loadingText.value = '删除连接中...'

  try {
    await connectionApi.deleteConnection(id)
    await fetchConnections()
    
    // 如果删除的是当前选中的连接，清除键数据
    if (selectedKeyData.value) {
      selectedKeyData.value = null
    }
    
    message.success('连接删除成功')
  } catch (error) {
    message.error('删除连接失败')
    console.error('删除连接失败:', error)
  } finally {
    globalLoading.value = false
  }
}

const handleConnectionSubmit = async (connection: Connection) => {
  dialogLoading.value = true
  loadingText.value = dialogMode.value === 'create' ? '创建连接中...' : '更新连接中...'

  try {
    if (dialogMode.value === 'create') {
      await connectionApi.createConnection(connection)
      message.success(`连接 "${connection.connectionName || connection.host}" 创建成功`)
    } else {
      await connectionApi.updateConnection(connection)
      message.success(`连接 "${connection.connectionName || connection.host}" 更新成功`)
    }
    
    showConnectionDialog.value = false
    await fetchConnections()
  } catch (error) {
    const action = dialogMode.value === 'create' ? '创建' : '更新'
    message.error(`${action}连接失败`)
    console.error(`${action}连接失败:`, error)
  } finally {
    dialogLoading.value = false
  }
}

// ==================== 键值管理 ====================

const handleSelectKey = async (data: {
  id: number
  db: number
  key: string
}) => {
  keyDataLoading.value = true
  loadingText.value = '加载键数据中...'

  try {
    // 首先获取键的类型
    const [keyType, ttl] = await Promise.all([
      redisApi.getKeyType(data.id, data.db, data.key),
      redisApi.getTTL(data.id, data.db, data.key)
    ])

    let value = ''
    // 根据类型决定是否需要获取值
    if (!['zset'].includes(keyType)) {
      // 除了 ZSet 类型外，其他类型都需要获取值来显示
      value = await redisApi.getValue(data.id, data.db, data.key)
    }

    selectedKeyData.value = {
      key: data.key,
      value: value,
      ttl: ttl,
      type: keyType,
      connectionId: data.id,
      database: data.db
    }

    message.success('键值获取成功')
  } catch (error) {
    message.error('获取键值失败')
    console.error('获取键值失败:', error)
  } finally {
    keyDataLoading.value = false
    loadingText.value = ''
  }
}

const handleSaveKey = async (key: string, value: string) => {
  if (!selectedKeyData.value) return

  keyDataLoading.value = true
  loadingText.value = '保存键值中...'

  try {
    await redisApi.setValue(selectedKeyData.value.connectionId, selectedKeyData.value.database, key, value)
    
    // 更新本地数据
    selectedKeyData.value.value = value
    message.success(`键 "${key}" 保存成功`)
  } catch (error) {
    message.error('保存键值失败')
    console.error('保存键值失败:', error)
  } finally {
    keyDataLoading.value = false
  }
}

const handleDeleteKey = async (key: string) => {
  if (!selectedKeyData.value) return

  keyDataLoading.value = true
  loadingText.value = '删除键中...'

  try {
    await redisApi.deleteKey(selectedKeyData.value.connectionId, selectedKeyData.value.database, key)
    
    selectedKeyData.value = null
    message.success(`键 "${key}" 删除成功`)
  } catch (error) {
    message.error('删除键失败')
    console.error('删除键失败:', error)
  } finally {
    keyDataLoading.value = false
  }
}

const handleRefreshKey = async () => {
  if (!selectedKeyData.value) return

  const { connectionId, database, key } = selectedKeyData.value
  await handleSelectKey({ id: connectionId, db: database, key })
}

// ==================== 其他操作 ====================

const handleShowSettings = () => {
  message.info('设置功能开发中...')
}

const handleShowAbout = () => {
  message.info('关于功能开发中...')
}

// ==================== 生命周期 ====================

onMounted(() => {
  fetchConnections()
})
</script>

<style scoped>
/* 这里不需要额外的样式，因为布局由组件处理 */
</style>