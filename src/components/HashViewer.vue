<template>
  <div class="hash-viewer">
    <div class="hash-header">
      <n-space justify="space-between" align="center">
        <div class="hash-info">
          <n-tag type="info" size="small">Hash</n-tag>
          <span class="key-name">{{ keyName }}</span>
          <n-tag size="small">{{ totalCount }} {{ $t('redis.hash.fieldCount') }}</n-tag>
        </div>
        <div class="hash-actions">
          <n-button size="small" type="primary" @click="handleAddField">
            <template #icon>
              <n-icon><Add16Regular /></n-icon>
            </template>
            {{ $t('redis.hash.addField') }}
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

    <div class="hash-content">
      <n-spin :show="loading">
        <n-empty v-if="!fields.length && !loading" :description="$t('redis.hash.emptyHash')" />
        <n-data-table
          v-else
          :columns="columns"
          :data="fields"
          :bordered="false"
          :single-line="false"
          size="small"
          max-height="400px"
          virtual-scroll
        />
      </n-spin>
    </div>

    <!-- 添加字段对话框 -->
    <n-modal v-model:show="showAddDialog" preset="dialog" :title="$t('redis.hash.addField')">
      <template #default>
        <n-form
          ref="addFormRef"
          :model="addForm"
          :rules="addFormRules"
          label-placement="left"
          label-width="80px"
        >
          <n-form-item :label="$t('redis.hash.field')" path="field">
            <n-input
              v-model:value="addForm.field"
              :placeholder="$t('redis.hash.enterFieldName')"
            />
          </n-form-item>
          <n-form-item label="字段值" path="value">
            <n-input
              v-model:value="addForm.value"
              type="textarea"
              :rows="3"
              :placeholder="$t('redis.hash.enterFieldValue')"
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

    <!-- 编辑字段对话框 -->
    <n-modal v-model:show="showEditDialog" preset="dialog" :title="$t('redis.hash.editField')">
      <template #default>
        <n-form
          ref="editFormRef"
          :model="editForm"
          :rules="editFormRules"
          label-placement="left"
          label-width="80px"
        >
          <n-form-item :label="$t('redis.hash.field')">
            <n-input :value="editForm.field" readonly />
          </n-form-item>
          <n-form-item label="字段值" path="value">
            <n-input
              v-model:value="editForm.value"
              type="textarea"
              :rows="3"
              :placeholder="$t('redis.hash.enterFieldValue')"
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

const props = defineProps<Props>()

const { t } = useI18n()
const message = useMessage()
const dialog = useDialog()

// 状态管理
const loading = ref(false)
const adding = ref(false)
const editing = ref(false)
const fields = ref<HashField[]>([])
const totalCount = ref(0)

// 对话框状态
const showAddDialog = ref(false)
const showEditDialog = ref(false)
const addFormRef = ref<FormInst>()
const editFormRef = ref<FormInst>()

// 表单数据
const addForm = reactive({
  field: '',
  value: ''
})

const editForm = reactive({
  field: '',
  value: ''
})

// 表单验证规则
const addFormRules = computed(() => ({
  field: {
    required: true,
    message: t('redis.hash.fieldRequired'),
    trigger: 'blur'
  },
  value: {
    required: true,
    message: t('redis.hash.valueRequired'),
    trigger: 'blur'
  }
}))

const editFormRules = computed(() => ({
  value: {
    required: true,
    message: t('redis.hash.valueRequired'),
    trigger: 'blur'
  }
}))

interface HashField {
  field: string
  value: string
}

// 表格列定义
const columns = computed<DataTableColumns<HashField>>(() => [
  {
    title: t('redis.hash.field'),
    key: 'field',
    width: 200,
    ellipsis: {
      tooltip: true
    }
  },
  {
    title: t('redis.hash.value'),
    key: 'value',
    ellipsis: {
      tooltip: true
    }
  },
  {
    title: t('common.actions'),
    key: 'actions',
    width: 120,
    render: (row: HashField) => {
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
          onClick: () => handleEditField(row)
        }, {
          default: () => [
            h('n-icon', null, { default: () => h(Edit16Regular) })
          ]
        }),
        h('n-button', {
          size: 'small',
          type: 'error',
          secondary: true,
          onClick: () => handleDeleteField(row.field)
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
      const hashData = JSON.parse(result) as Record<string, string>
      fields.value = Object.entries(hashData).map(([field, value]) => ({ field, value }))
      totalCount.value = fields.value.length
    } else {
      fields.value = []
      totalCount.value = 0
    }
  } catch (error) {
    message.error(t('errors.loadError'))
    console.error('Failed to load Hash data:', error)
  } finally {
    loading.value = false
  }
}

const refreshData = () => {
  loadData()
}

const handleAddField = () => {
  addForm.field = ''
  addForm.value = ''
  showAddDialog.value = true
}

const handleConfirmAdd = async () => {
  if (!addFormRef.value) return
  
  try {
    await addFormRef.value.validate()
    adding.value = true
    
    await redisApi.hset(props.connectionId, props.database, props.keyName, addForm.field, addForm.value)
    message.success(t('redis.hash.addFieldSuccess'))
    showAddDialog.value = false
    await loadData()
  } catch (error) {
    if (error && typeof error === 'object' && 'message' in error) {
      return
    }
    message.error(t('redis.hash.addFieldFailed'))
    console.error('Failed to add field:', error)
  } finally {
    adding.value = false
  }
}

const handleEditField = (field: HashField) => {
  editForm.field = field.field
  editForm.value = field.value
  showEditDialog.value = true
}

const handleConfirmEdit = async () => {
  if (!editFormRef.value) return
  
  try {
    await editFormRef.value.validate()
    editing.value = true
    
    await redisApi.hset(props.connectionId, props.database, props.keyName, editForm.field, editForm.value)
    message.success(t('redis.hash.updateFieldSuccess'))
    showEditDialog.value = false
    await loadData()
  } catch (error) {
    if (error && typeof error === 'object' && 'message' in error) {
      return
    }
    message.error(t('redis.hash.updateFieldFailed'))
    console.error('Failed to update field:', error)
  } finally {
    editing.value = false
  }
}

const handleDeleteField = (field: string) => {
  dialog.warning({
    title: t('common.confirmDelete'),
    content: t('redis.hash.confirmDeleteField', { field }),
    positiveText: t('common.delete'),
    negativeText: t('common.cancel'),
    onPositiveClick: async () => {
      try {
        await redisApi.hdel(props.connectionId, props.database, props.keyName, field)
        message.success(t('redis.hash.deleteFieldSuccess'))
        await loadData()
      } catch (error) {
        message.error(t('redis.hash.deleteFieldFailed'))
        console.error('Failed to delete field:', error)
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
.hash-viewer {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
}

.hash-header {
  padding: 16px;
  border-bottom: 1px solid var(--n-border-color);
  background: var(--n-color);
}

.hash-info {
  display: flex;
  align-items: center;
  gap: 8px;
}

.key-name {
  font-weight: 500;
  color: var(--n-text-color);
}

.hash-content {
  flex: 1;
  padding: 16px;
  overflow: hidden;
}

.hash-actions {
  display: flex;
  gap: 8px;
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