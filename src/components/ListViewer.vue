<template>
  <div class="list-viewer">
    <div class="list-header">
      <n-space justify="space-between" align="center">
        <div class="list-info">
          <n-tag type="info" size="small">List</n-tag>
          <span class="key-name">{{ keyName }}</span>
          <n-tag size="small">{{ totalCount }} {{ $t('redis.list.elementCount') }}</n-tag>
        </div>
        <div class="list-actions">
          <n-button size="small" type="primary" @click="handleAddElement">
            <template #icon>
              <n-icon><Add16Regular /></n-icon>
            </template>
            {{ $t('redis.list.addItem') }}
          </n-button>
          <n-button size="small" @click="refreshData">
            <template #icon>
              <n-icon><ArrowSync16Regular /></n-icon>
            </template>
            {{ $t('common.refresh') }}
          </n-button>
        </div>
      </n-space>
    </div>

    <div class="list-content">
      <n-spin :show="loading">
        <n-empty v-if="!elements.length && !loading" :description="$t('redis.list.emptyList')" />
        <n-data-table
          v-else
          :columns="columns"
          :data="elements"
          :bordered="false"
          :single-line="false"
          size="small"
          max-height="400px"
          virtual-scroll
        />
      </n-spin>
    </div>

    <!-- 添加元素对话框 -->
    <n-modal v-model:show="showAddDialog" preset="dialog" :title="$t('redis.list.addItem')">
      <template #default>
        <n-form
          ref="addFormRef"
          :model="addForm"
          :rules="addFormRules"
          label-placement="left"
          label-width="80px"
        >
          <n-form-item :label="$t('redis.list.position')" path="position">
            <n-select
              v-model:value="addForm.position"
              :options="positionOptions"
              :placeholder="$t('redis.list.selectPosition')"
            />
          </n-form-item>
          <n-form-item label="值" path="value">
            <n-input
              v-model:value="addForm.value"
              type="textarea"
              :rows="3"
              :placeholder="$t('redis.list.enterElementValue')"
            />
          </n-form-item>
        </n-form>
      </template>
      <template #action>
        <n-space>
          <n-button @click="showAddDialog = false">{{ $t('common.cancel') }}</n-button>
          <n-button type="primary" @click="handleConfirmAdd" :loading="adding">
            {{ $t('common.confirm') }}
          </n-button>
        </n-space>
      </template>
    </n-modal>

    <!-- 编辑元素对话框 -->
    <n-modal v-model:show="showEditDialog" preset="dialog" :title="$t('redis.list.editItem')">
      <template #default>
        <n-form
          ref="editFormRef"
          :model="editForm"
          :rules="editFormRules"
          label-placement="left"
          label-width="80px"
        >
          <n-form-item :label="$t('redis.list.index')">
            <n-input :value="editForm.index.toString()" readonly />
          </n-form-item>
          <n-form-item label="值" path="value">
            <n-input
              v-model:value="editForm.value"
              type="textarea"
              :rows="3"
              :placeholder="$t('redis.list.enterElementValue')"
            />
          </n-form-item>
        </n-form>
      </template>
      <template #action>
        <n-space>
          <n-button @click="showEditDialog = false">{{ $t('common.cancel') }}</n-button>
          <n-button type="primary" @click="handleConfirmEdit" :loading="editing">
            {{ $t('common.confirm') }}
          </n-button>
        </n-space>
      </template>
    </n-modal>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted, watch, h } from 'vue'
import { useMessage, useDialog, type FormInst, type DataTableColumns } from 'naive-ui'
import { useI18n } from 'vue-i18n'
import {
  Add16Regular,
  ArrowSync16Regular,
  Edit16Regular,
  Delete16Regular
} from '@vicons/fluent'
import redisApi from '../api/redis'

interface Props {
  connectionId: number
  database: number
  keyName: string
}

interface ListElement {
  index: number
  value: string
}

const props = defineProps<Props>()

const { t } = useI18n()
const message = useMessage()
const dialog = useDialog()

// 状态管理
const loading = ref(false)
const adding = ref(false)
const editing = ref(false)
const elements = ref<ListElement[]>([])
const totalCount = ref(0)

// 对话框状态
const showAddDialog = ref(false)
const showEditDialog = ref(false)
const addFormRef = ref<FormInst>()
const editFormRef = ref<FormInst>()

// 表单数据
const addForm = reactive({
  position: 'tail',
  value: ''
})

const editForm = reactive({
  index: 0,
  value: ''
})

// 表单验证规则
const addFormRules = computed(() => ({
  value: {
    required: true,
    message: t('redis.list.elementValueRequired'),
    trigger: 'blur'
  }
}))

const editFormRules = computed(() => ({
  value: {
    required: true,
    message: t('redis.list.elementValueRequired'),
    trigger: 'blur'
  }
}))

// 位置选项
const positionOptions = computed(() => [
  { label: t('redis.list.addLeft'), value: 'head' },
  { label: t('redis.list.addRight'), value: 'tail' }
])

// 表格列定义
const columns = computed<DataTableColumns<ListElement>>(() => [
  {
    title: t('redis.list.index'),
    key: 'index',
    width: 80
  },
  {
    title: t('redis.list.value'),
    key: 'value',
    ellipsis: {
      tooltip: true
    }
  },
  {
    title: t('common.actions'),
    key: 'actions',
    width: 120,
    render: (row) => {
      return h('div', { 
        class: 'action-buttons',
        style: {
          display: 'flex',
          gap: '8px',
          alignItems: 'center',
          justifyContent: 'center'
        }
      }, [
        h('n-button', {
          size: 'small',
          type: 'primary',
          secondary: true,
          onClick: () => handleEditElement(row)
        }, {
          default: () => [
            h('n-icon', null, { default: () => h(Edit16Regular) })
          ]
        }),
        h('n-button', {
          size: 'small',
          type: 'error',
          secondary: true,
          onClick: () => handleDeleteElement(row.index)
        }, {
          default: () => [
            h('n-icon', null, { default: () => h(Delete16Regular) })
          ]
        })
      ])
    }
  }
])

// 方法
const loadData = async () => {
  loading.value = true
  try {
    const result = await redisApi.getValue(props.connectionId, props.database, props.keyName)
    if (result) {
      const listData = JSON.parse(result) as string[]
      elements.value = listData.map((value, index) => ({ index, value }))
      totalCount.value = listData.length
    } else {
      elements.value = []
      totalCount.value = 0
    }
  } catch (error) {
    message.error(t('errors.loadError'))
    console.error('Failed to load List data:', error)
  } finally {
    loading.value = false
  }
}

const refreshData = () => {
  loadData()
}

const handleAddElement = () => {
  addForm.position = 'tail'
  addForm.value = ''
  showAddDialog.value = true
}

const handleConfirmAdd = async () => {
  if (!addFormRef.value) return
  
  try {
    await addFormRef.value.validate()
    adding.value = true
    
    // 调用相应的Redis命令
    if (addForm.position === 'head') {
      await redisApi.lpush(props.connectionId, props.database, props.keyName, addForm.value)
    } else {
      await redisApi.rpush(props.connectionId, props.database, props.keyName, addForm.value)
    }
    
    message.success(t('redis.list.addElementSuccess'))
    showAddDialog.value = false
    await loadData()
  } catch (error) {
    if (error && typeof error === 'object' && 'message' in error) {
      return
    }
    message.error(t('redis.list.addElementFailed'))
    console.error('Failed to add element:', error)
  } finally {
    adding.value = false
  }
}

const handleEditElement = (element: ListElement) => {
  editForm.index = element.index
  editForm.value = element.value
  showEditDialog.value = true
}

const handleConfirmEdit = async () => {
  if (!editFormRef.value) return
  
  try {
    await editFormRef.value.validate()
    editing.value = true
    
    await redisApi.lset(props.connectionId, props.database, props.keyName, editForm.index, editForm.value)
    message.success(t('redis.list.updateElementSuccess'))
    showEditDialog.value = false
    await loadData()
  } catch (error) {
    if (error && typeof error === 'object' && 'message' in error) {
      return
    }
    message.error(t('redis.list.updateElementFailed'))
    console.error('Failed to update element:', error)
  } finally {
    editing.value = false
  }
}

const handleDeleteElement = (index: number) => {
  dialog.warning({
    title: t('common.confirmDelete'),
    content: t('redis.list.confirmDeleteElement', { index }),
    positiveText: t('common.delete'),
    negativeText: t('common.cancel'),
    onPositiveClick: async () => {
      try {
        // 先获取元素值，然后删除
        const element = elements.value.find(e => e.index === index)
        if (element) {
          await redisApi.lrem(props.connectionId, props.database, props.keyName, 1, element.value)
          message.success(t('redis.list.deleteElementSuccess'))
          await loadData()
        }
      } catch (error) {
        message.error(t('redis.list.deleteElementFailed'))
        console.error('Failed to delete element:', error)
      }
    }
  })
}

// 生命周期
onMounted(() => {
  loadData()
})

// 监听键名变化
watch(() => props.keyName, () => {
  loadData()
})
</script>

<style scoped>
.list-viewer {
  display: flex;
  flex-direction: column;
  gap: 16px;
  height: 100%;
}

.list-header {
  padding: 16px;
  border-bottom: 1px solid var(--n-border-color);
}

.list-info {
  display: flex;
  align-items: center;
  gap: 8px;
}

.key-name {
  font-weight: 500;
  color: var(--n-text-color-1);
}

.list-content {
  flex: 1;
  padding: 0 16px 16px;
  overflow: hidden;
}

:deep(.n-data-table-th) {
  background-color: var(--n-table-header-color);
}

:deep(.n-data-table-td) {
  border-bottom: 1px solid var(--n-divider-color);
}

/* 增强按钮动画效果 */
:deep(.action-buttons .n-button) {
  transition: all 0.3s ease;
  cursor: pointer;
  min-width: 32px;
  height: 32px;
  display: flex;
  align-items: center;
  justify-content: center;
}

:deep(.action-buttons .n-button:hover) {
  transform: translateY(-2px) scale(1.1);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.2);
}

/* 图标动画 */
:deep(.action-buttons .n-button .n-icon) {
  transition: all 0.3s ease;
  transform-origin: center;
}

:deep(.action-buttons .n-button:hover .n-icon) {
  transform: rotate(360deg) scale(1.2);
}
</style>