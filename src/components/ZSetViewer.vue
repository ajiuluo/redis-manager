<template>
  <div class="zset-viewer">
    <div class="zset-header">
      <n-space justify="space-between" align="center">
        <div class="zset-info">
          <n-tag type="info" size="small">ZSet</n-tag>
          <span class="key-name">{{ keyName }}</span>
          <n-tag size="small">{{ totalCount }} {{ $t('redis.zset.memberCount') }}</n-tag>
        </div>
        <div class="zset-actions">
          <n-button-group size="small">
            <n-button
              :type="sortOrder === 'asc' ? 'primary' : 'default'"
              @click="setSortOrder('asc')"
            >
              <template #icon>
                <n-icon><TextSortAscending16Regular /></n-icon>
              </template>
              {{ $t('redis.zset.sortAsc') }}
            </n-button>
            <n-button
              :type="sortOrder === 'desc' ? 'primary' : 'default'"
              @click="setSortOrder('desc')"
            >
              <template #icon>
                <n-icon><TextSortDescending16Regular /></n-icon>
              </template>
              {{ $t('redis.zset.sortDesc') }}
            </n-button>
          </n-button-group>
          <n-button size="small" type="primary" @click="handleAddMember">
            <template #icon>
              <n-icon><Add16Regular /></n-icon>
            </template>
            {{ $t('redis.zset.addMember') }}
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

    <div class="zset-content">
      <n-spin :show="loading">
        <n-empty v-if="!members.length && !loading" :description="$t('redis.zset.emptyZSet')" />
        <n-data-table
          v-else
          :columns="columns"
          :data="members"
          :bordered="false"
          :single-line="false"
          size="small"
          max-height="400px"
          virtual-scroll
        />
      </n-spin>
    </div>

    <!-- 添加成员对话框 -->
    <n-modal v-model:show="showAddDialog" preset="dialog" :title="$t('redis.zset.addMember')">
      <template #default>
        <n-form
          ref="addFormRef"
          :model="addForm"
          :rules="addFormRules"
          label-placement="left"
          label-width="80px"
        >
          <n-form-item :label="$t('redis.zset.member')" path="member">
            <n-input
              v-model:value="addForm.member"
              :placeholder="$t('redis.zset.enterMemberName')"
            />
          </n-form-item>
          <n-form-item label="分数" path="score">
            <n-input-number
              v-model:value="addForm.score"
              :placeholder="$t('redis.zset.enterScore')"
              :precision="2"
              style="width: 100%"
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

    <!-- 编辑分数对话框 -->
    <n-modal v-model:show="showEditDialog" preset="dialog" :title="$t('redis.zset.editMember')">
      <template #default>
        <n-form
          ref="editFormRef"
          :model="editForm"
          :rules="editFormRules"
          label-placement="left"
          label-width="80px"
        >
          <n-form-item :label="$t('redis.zset.member')">
            <n-input :value="editForm.member" readonly />
          </n-form-item>
          <n-form-item label="分数" path="score">
            <n-input-number
              v-model:value="editForm.score"
              :placeholder="$t('redis.zset.enterScore')"
              :precision="2"
              style="width: 100%"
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
  TextSortAscending16Regular,
  TextSortDescending16Regular,
  Add16Regular,
  ArrowSync16Regular,
  Edit16Regular,
  Delete16Regular
} from '@vicons/fluent'
import redisApi, { type ZSetMember } from '../api/redis'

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
const members = ref<ZSetMember[]>([])
const totalCount = ref(0)
const sortOrder = ref<'asc' | 'desc'>('asc')

// 对话框状态
const showAddDialog = ref(false)
const showEditDialog = ref(false)
const addFormRef = ref<FormInst>()
const editFormRef = ref<FormInst>()

// 表单数据
const addForm = reactive({
  member: '',
  score: 0
})

const editForm = reactive({
  member: '',
  score: 0
})

// 表单验证规则
const addFormRules = computed(() => ({
  member: {
    required: true,
    message: t('redis.zset.memberRequired'),
    trigger: 'blur'
  },
  score: {
    required: true,
    type: 'number',
    message: t('redis.zset.scoreRequired'),
    trigger: 'blur'
  }
}))

const editFormRules = computed(() => ({
  score: {
    required: true,
    type: 'number',
    message: t('redis.zset.scoreRequired'),
    trigger: 'blur'
  }
}))

// 表格列定义
const columns = computed<DataTableColumns<ZSetMember>>(() => [
  {
    title: t('redis.zset.rank'),
    key: 'rank',
    width: 80,
    render: (_, index) => index + 1
  },
  {
    title: t('redis.zset.member'),
    key: 'member',
    ellipsis: {
      tooltip: true
    }
  },
  {
    title: t('redis.zset.score'),
    key: 'score',
    width: 120,
    render: (row) => row.score.toFixed(2)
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
          onClick: () => handleEditMember(row)
        }, {
          default: () => [
            h('n-icon', null, { default: () => h(Edit16Regular) })
          ]
        }),
        h('n-button', {
          size: 'small',
          type: 'error',
          secondary: true,
          onClick: () => handleDeleteMember(row.member)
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
    const result = sortOrder.value === 'asc' 
      ? await redisApi.zrangeWithScores(props.connectionId, props.database, props.keyName, 0, -1)
      : await redisApi.zrevrangeWithScores(props.connectionId, props.database, props.keyName, 0, -1)
    
    members.value = result.members
    totalCount.value = result.total_count
  } catch (error) {
    message.error(t('errors.loadError'))
    console.error('Failed to load ZSet data:', error)
  } finally {
    loading.value = false
  }
}

const setSortOrder = (order: 'asc' | 'desc') => {
  sortOrder.value = order
  loadData()
}

const refreshData = () => {
  loadData()
}

const handleAddMember = () => {
  addForm.member = ''
  addForm.score = 0
  showAddDialog.value = true
}

const handleConfirmAdd = async () => {
  if (!addFormRef.value) return
  
  try {
    await addFormRef.value.validate()
    adding.value = true
    
    await redisApi.zadd(props.connectionId, props.database, props.keyName, addForm.score, addForm.member)
    message.success(t('redis.zset.addMemberSuccess'))
    showAddDialog.value = false
    await loadData()
  } catch (error) {
    if (error && typeof error === 'object' && 'message' in error) {
      // 表单验证错误
      return
    }
    message.error(t('redis.zset.addMemberFailed'))
    console.error('Failed to add member:', error)
  } finally {
    adding.value = false
  }
}

const handleEditMember = (member: ZSetMember) => {
  editForm.member = member.member
  editForm.score = member.score
  showEditDialog.value = true
}

const handleConfirmEdit = async () => {
  if (!editFormRef.value) return
  
  try {
    await editFormRef.value.validate()
    editing.value = true
    
    // 更新分数实际上是重新添加相同的成员
    await redisApi.zadd(props.connectionId, props.database, props.keyName, editForm.score, editForm.member)
    message.success(t('redis.zset.updateScoreSuccess'))
    showEditDialog.value = false
    await loadData()
  } catch (error) {
    if (error && typeof error === 'object' && 'message' in error) {
      // 表单验证错误
      return
    }
    message.error(t('redis.zset.updateScoreFailed'))
    console.error('Failed to update score:', error)
  } finally {
    editing.value = false
  }
}

const handleDeleteMember = (member: string) => {
  dialog.warning({
    title: t('common.confirmDelete'),
    content: t('redis.zset.confirmDeleteMember', { member }),
    positiveText: t('common.delete'),
    negativeText: t('common.cancel'),
    onPositiveClick: async () => {
      try {
        await redisApi.zrem(props.connectionId, props.database, props.keyName, member)
        message.success(t('redis.zset.deleteMemberSuccess'))
        await loadData()
      } catch (error) {
        message.error(t('redis.zset.deleteMemberFailed'))
        console.error('Failed to delete member:', error)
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
.zset-viewer {
  display: flex;
  flex-direction: column;
  gap: 16px;
  height: 100%;
}

.zset-header {
  padding: 16px;
  border-bottom: 1px solid var(--n-border-color);
}

.zset-info {
  display: flex;
  align-items: center;
  gap: 8px;
}

.key-name {
  font-weight: 500;
  color: var(--n-text-color-1);
}

.zset-content {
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