import React, { useState, useEffect, useMemo, useRef } from 'react';
import './App.css';
import { NydApiClient } from './api';

import { fractionalIndexBetween } from './fractional';
import {
  InboxIcon,
  TodayCalendarIcon,
  PriorityFlagIcon,
  AtIcon,
  HashIcon,
  WarningIcon,
  DeadlineIcon,
  GripIcon,
  getProjectColor,
  getDateUrgencyColor,
  getDateUrgencyTooltip,
  formatDisplayDateTime,
  PROJECT_COLORS,
  PRIORITY_META,
} from './icons';

import { formatLocalDate } from './components/LabelSelectorPopover';
import { IsoDateInput } from './components/IsoDateInput';
import { TaskContextMenu } from './components/TaskContextMenu';
import { ProjectContextMenu } from './components/ProjectContextMenu';
import { FilterContextMenu } from './components/FilterContextMenu';
import { SidebarNavItem } from './components/SidebarNav';
import {
  BUILT_IN_VIEW_FILTERS,
  getEffectiveTzOffsetMinutes,
  queryMentionsCompleted,
} from './filters';

const mapTaskNode = (t) => ({
  id: t.id,
  title: t.title,
  description: t.description,
  status: t.status,
  isCompleted: t.isCompleted || t.status === 'Done',
  priority: t.priority,
  sortKey: t.sortKey,
  dueDate: t.dueDate,
  due: t.due || null,
  recurrence: t.recurrence || null,
  deadline: t.deadline?.date || (typeof t.deadline === 'string' ? t.deadline : null),
  startDate: t.startDate,
  labels: t.labels || [],
  projectId: t.project?.id || null,
  projectName: t.project?.name || null,
  parentTaskId: t.parent?.id || null,
  parentTaskTitle: t.parent?.title || null,
  assignee: t.assignee,
  creator: t.creator,
  createdAt: t.createdAt,
  updatedAt: t.updatedAt,
});
import { AppHeader } from './components/AppHeader';
import { Sidebar } from './components/Sidebar';
import { MainContent } from './components/MainContent';
import { TaskDetailPanel } from './components/TaskDetailPanel';
import { AuthScreen } from './components/AuthScreen';
import { FilterModal } from './components/FilterModal';
import { LabelModal } from './components/LabelModal';
import { LabelContextMenu } from './components/LabelContextMenu';

import { AccountModals } from './components/AccountModals';
import { CustomRecurrenceModal } from './components/CustomRecurrenceModal';
import { formatRecurrenceRule } from './recurrence';
import { ImportModal } from './components/ImportModal';
import { AddTaskModal } from './components/AddTaskModal';

const MOBILE_MEDIA_QUERY = '(max-width: 768px)';

function isMobileViewport() {
  if (typeof window === 'undefined') return false;
  if (typeof window.matchMedia === 'function') {
    return window.matchMedia(MOBILE_MEDIA_QUERY).matches;
  }
  return window.innerWidth <= 768;
}

export { IsoDateInput, isMobileViewport };
export function App() {
  const isEmbedded = !import.meta.env.DEV;
  // Connection / backend mode: 'server' (direct GraphQL/REST) vs 'bridge' (local REST bridge / CLI)
  const [backendMode, setBackendMode] = useState(() => {
    if (isEmbedded) return 'server';
    const stored = localStorage.getItem('nyd_cli_mode');
    return stored === 'uniffi' ? 'bridge' : (stored || 'server');
  });
  const [serverUrl, setServerUrl] = useState(() =>
    isEmbedded ? '' : (localStorage.getItem('nyd_server') || '')
  );
  const [bridgeUrl, setBridgeUrl] = useState(() =>
    isEmbedded ? '' : (localStorage.getItem('nyd_bridge') || 'http://127.0.0.1:5174')
  );
  const [workspaceId, setWorkspaceId] = useState(
    localStorage.getItem('nyd_ws') || ''
  );
  const [userId, setUserId] = useState(
    localStorage.getItem('nyd_user') || ''
  );
  const [apiToken, setApiToken] = useState(
    localStorage.getItem('nyd_token') || ''
  );

  // Current user & authentication state
  const [currentUser, setCurrentUser] = useState(null);
  const [authStatus, setAuthStatus] = useState({ loading: true, needsSetup: false, userCount: 0, allowRegistration: false });
  const [authScreenTab, setAuthScreenTab] = useState('login');
  const [authScreenForm, setAuthScreenForm] = useState({ username: '', password: '', displayName: '', email: '', token: '' });
  const [authScreenError, setAuthScreenError] = useState(null);
  const [authScreenLoading, setAuthScreenLoading] = useState(false);
  const [showAuthModal, setShowAuthModal] = useState(false);
  const [authModalTab, setAuthModalTab] = useState('signup');
  const [authForm, setAuthForm] = useState({ username: '', displayName: '', email: '', token: '' });
  const [authError, setAuthError] = useState(null);
  const [authLoading, setAuthLoading] = useState(false);
  const [passwordForm, setPasswordForm] = useState({ currentPassword: '', newPassword: '', confirmPassword: '' });
  const [passwordMsg, setPasswordMsg] = useState(null);
  const [passwordLoading, setPasswordLoading] = useState(false);

  // Admin user management state
  const [showAdminModal, setShowAdminModal] = useState(false);
  const [adminUsers, setAdminUsers] = useState([]);
  const [adminLoading, setAdminLoading] = useState(false);
  const [adminError, setAdminError] = useState(null);
  const [adminSearch, setAdminSearch] = useState('');
  const [adminNewUserOpen, setAdminNewUserOpen] = useState(false);
  const [adminNewUserForm, setAdminNewUserForm] = useState({ username: '', password: '', displayName: '', email: '', isAdmin: false });
  const [adminActionLoading, setAdminActionLoading] = useState(false);
  const [adminPasswordModalUser, setAdminPasswordModalUser] = useState(null);
  const [adminPasswordInput, setAdminPasswordInput] = useState('');
  const [adminPasswordError, setAdminPasswordError] = useState(null);
  const [adminPasswordLoading, setAdminPasswordLoading] = useState(false);
  const [adminConfig, setAdminConfig] = useState({ allowRegistration: true });
  const [adminConfigLoading, setAdminConfigLoading] = useState(false);
  const [adminConfigSuccess, setAdminConfigSuccess] = useState(false);
  const [showApiToken, setShowApiToken] = useState(false);
  const [serverConnectionError, setServerConnectionError] = useState(null);

  // Workspace members & invites state
  const [showWorkspaceMembersModal, setShowWorkspaceMembersModal] = useState(false);
  const [workspaceMembers, setWorkspaceMembers] = useState([]);
  const [loadingMembers, setLoadingMembers] = useState(false);
  const [memberActionError, setMemberActionError] = useState(null);
  const [memberActionSuccess, setMemberActionSuccess] = useState(null);
  const [inviteForm, setInviteForm] = useState({ identifier: '', role: 'Editor' });
  const [isInvitingMember, setIsInvitingMember] = useState(false);

  const normalizeUser = (u) => {
    if (!u) return null;
    return {
      ...u,
      isAdmin: Boolean(u.isAdmin ?? u.is_admin),
      is_admin: Boolean(u.isAdmin ?? u.is_admin),
      displayName: u.displayName || u.display_name || u.username,
      display_name: u.displayName || u.display_name || u.username,
    };
  };

  const openAuthModal = () => {
    setPasswordMsg(null);
    setAuthError(null);
    setAuthModalTab(authStatus.allowRegistration ? 'signup' : 'switch');
    setShowAuthModal(true);
  };

  // Token reveal modal (shows newly created token for copying)
  const [tokenRevealModal, setTokenRevealModal] = useState(null);

  // App UI state
  const [sidebarOpen, setSidebarOpen] = useState(() => !isMobileViewport());
  const [currentView, setCurrentView] = useState(() => {
    if (typeof window !== 'undefined') {
      const p = new URLSearchParams(window.location.search);
      return p.get('view') || 'inbox';
    }
    return 'inbox';
  });
  const [searchQuery, setSearchQuery] = useState('');
  const [tasks, setTasks] = useState([]);
  const [deletedTasks, setDeletedTasks] = useState([]);
  const [projects, setProjects] = useState([]);
  const [workspaceLabels, setWorkspaceLabels] = useState([]);
  const [workspaceFilters, setWorkspaceFilters] = useState([]);
  const [viewCounts, setViewCounts] = useState({ inbox: 0, today: 0, upcoming: 0 });
  const [tzOverride, setTzOverride] = useState(() => {
    if (typeof window !== 'undefined') {
      return localStorage.getItem('nyd_tz_offset') || 'auto';
    }
    return 'auto';
  });
  const effectiveTzOffset = useMemo(() => getEffectiveTzOffsetMinutes(tzOverride), [tzOverride]);
  const skipNextCountRefreshRef = useRef(false);

  useEffect(() => {
    if (typeof window !== 'undefined') {
      localStorage.setItem('nyd_tz_offset', tzOverride);
    }
  }, [tzOverride]);
  const [serverFilteredTasks, setServerFilteredTasks] = useState(null);
  const [filterError, setFilterError] = useState('');
  const [showFilterModal, setShowFilterModal] = useState(false);
  const [editingFilter, setEditingFilter] = useState(null);
  const [filterModalInitialQuery, setFilterModalInitialQuery] = useState('');
  const [filterModalError, setFilterModalError] = useState('');
  const [workspaceMeta, setWorkspaceMeta] = useState(null);
  const [workspacesList, setWorkspacesList] = useState([]);
  const [isWorkspaceMenuOpen, setIsWorkspaceMenuOpen] = useState(false);
  const [isSidebarWorkspaceOpen, setIsSidebarWorkspaceOpen] = useState(false);
  const [mobileSearchOpen, setMobileSearchOpen] = useState(false);
  const [showNewWorkspaceModal, setShowNewWorkspaceModal] = useState(false);
  const [showImportModal, setShowImportModal] = useState(false);
  const [showAddTaskModal, setShowAddTaskModal] = useState(false);
  const [newWorkspaceName, setNewWorkspaceName] = useState('');
  const [contextMenu, setContextMenu] = useState(null);
  const [projectContextMenu, setProjectContextMenu] = useState(null);
  const [filterContextMenu, setFilterContextMenu] = useState(null);
  const [labelContextMenu, setLabelContextMenu] = useState(null);
  const [showLabelModal, setShowLabelModal] = useState(false);
  const [customRecurrenceTask, setCustomRecurrenceTask] = useState(null);
  const [isCompletedSectionCollapsed, setIsCompletedSectionCollapsed] = useState(false);

  // Markdown & Drag-and-Drop state
  const [selectedTaskIds, setSelectedTaskIds] = useState(() => new Set());
  const lastSelectedTaskIdRef = useRef(null);
  const [isEditingDesc, setIsEditingDesc] = useState(false);
  const [draggedItem, setDraggedItem] = useState(null); // { type: 'task' | 'project', id, ... }
  const [dragOverTarget, setDragOverTarget] = useState(null); // { type, id, position: 'top' | 'bottom' | 'inside' }

  // Touch Drag-and-Drop state (long-press to drag, release to drop on touch/mobile devices)
  const [touchDragActive, setTouchDragActive] = useState(false);
  const [touchDragPos, setTouchDragPos] = useState({ x: 0, y: 0 });
  const [touchGhostItem, setTouchGhostItem] = useState(null);

  // PWA Install prompt state
  const [installPrompt, setInstallPrompt] = useState(null);
  const [isStandalone, setIsStandalone] = useState(() => {
    return (
      (typeof window !== 'undefined' &&
        window.matchMedia('(display-mode: standalone)').matches) ||
      (typeof navigator !== 'undefined' && navigator.standalone)
    );
  });

  useEffect(() => {
    if (typeof window !== 'undefined' && window.__nyd_deferred_prompt) {
      setInstallPrompt(window.__nyd_deferred_prompt);
    }

    const handleBeforeInstallPrompt = (e) => {
      e.preventDefault();
      if (typeof window !== 'undefined') {
        window.__nyd_deferred_prompt = e;
      }
      setInstallPrompt(e);
    };

    const handleInstallReady = () => {
      if (typeof window !== 'undefined' && window.__nyd_deferred_prompt) {
        setInstallPrompt(window.__nyd_deferred_prompt);
      }
    };

    const handleAppInstalled = () => {
      setInstallPrompt(null);
      if (typeof window !== 'undefined') {
        window.__nyd_deferred_prompt = null;
      }
      setIsStandalone(true);
    };

    window.addEventListener('beforeinstallprompt', handleBeforeInstallPrompt);
    window.addEventListener('nyd-install-ready', handleInstallReady);
    window.addEventListener('appinstalled', handleAppInstalled);
    return () => {
      window.removeEventListener('beforeinstallprompt', handleBeforeInstallPrompt);
      window.removeEventListener('nyd-install-ready', handleInstallReady);
      window.removeEventListener('appinstalled', handleAppInstalled);
    };
  }, []);

  const handleInstallClick = async () => {
    const promptEvent =
      installPrompt ||
      (typeof window !== 'undefined' ? window.__nyd_deferred_prompt : null);
    if (!promptEvent) {
      alert(
        'To install NotYetDone in Brave:\n\n' +
        '1. Check the address bar for the install icon (a monitor with a down arrow) on the right side.\n' +
        '2. Or open Brave Menu (⋮) → "Save and share" → "Install NotYetDone" (or "Create shortcut..." with "Open as window" checked).'
      );
      return;
    }
    await promptEvent.prompt();
    const choice = await promptEvent.userChoice;
    if (choice?.outcome === 'accepted') {
      setInstallPrompt(null);
      if (typeof window !== 'undefined') {
        window.__nyd_deferred_prompt = null;
      }
    }
  };

  const touchHoldTimerRef = useRef(null);
  const touchStartPosRef = useRef({ x: 0, y: 0 });
  const touchCandidateRef = useRef(null);
  const touchDragActiveRef = useRef(false);
  const touchJustDraggedRef = useRef(false);
  const currentDragOverRef = useRef(null);
  const currentDraggedItemRef = useRef(null);
  const executeDropRef = useRef(null);

  const handleTouchStart = (e, item) => {
    if (e.touches.length > 1) return;
    const touch = e.touches[0];
    touchStartPosRef.current = { x: touch.clientX, y: touch.clientY };
    touchCandidateRef.current = item;

    if (touchHoldTimerRef.current) {
      clearTimeout(touchHoldTimerRef.current);
    }

    touchHoldTimerRef.current = setTimeout(() => {
      try {
        if (typeof navigator !== 'undefined' && navigator.vibrate) {
          navigator.vibrate(45);
        }
      } catch (_) {}

      touchDragActiveRef.current = true;
      setTouchDragActive(true);
      currentDraggedItemRef.current = touchCandidateRef.current;
      setDraggedItem(touchCandidateRef.current);
      setTouchGhostItem(touchCandidateRef.current);
      setTouchDragPos({ x: touch.clientX, y: touch.clientY });
    }, 300);
  };

  const handleTouchEndClean = () => {
    if (touchHoldTimerRef.current) {
      clearTimeout(touchHoldTimerRef.current);
      touchHoldTimerRef.current = null;
    }
  };

  const detectDropTarget = (clientX, clientY, dragged) => {
    if (!dragged) return null;
    const el = document.elementFromPoint(clientX, clientY);
    if (!el) return null;

    // Check root projects section header
    const rootProjectsEl = el.closest('[data-drag-root-projects]');
    if (rootProjectsEl && dragged.type === 'project') {
      return { type: 'root-projects' };
    }

    // Check project subtree end drop slots
    const subtreeEndEl = el.closest('[data-drag-subtree-end]');
    if (subtreeEndEl && dragged.type === 'project') {
      const parentId = subtreeEndEl.getAttribute('data-drag-subtree-end');
      return { type: 'project-subtree-end', parentId };
    }

    // Check project nav targets (including inbox)
    const projEl = el.closest('[data-drag-project-id]');
    if (projEl) {
      const projId = projEl.getAttribute('data-drag-project-id');
      if (dragged.type === 'task') {
        return { type: 'project-target', id: projId };
      }
      if (dragged.type === 'project' && dragged.id !== projId && projId !== 'inbox') {
        const targetP = projects.find((p) => p.id === projId);
        const pDepth = targetP?.effectiveParentId || targetP?.parent?.id ? 1 : 0;
        const rect = projEl.getBoundingClientRect();
        const relY = clientY - rect.top;
        const relX = clientX - rect.left;
        let pos = 'inside';
        if (pDepth > 0) {
          if (relX > 160 && relY >= rect.height * 0.35 && relY <= rect.height * 0.65) {
            pos = 'inside';
          } else {
            pos = relY < rect.height * 0.5 ? 'top' : 'bottom';
          }
        } else {
          if (relY < rect.height * 0.35) pos = 'top';
          else if (relY > rect.height * 0.65) pos = 'bottom';
          else pos = 'inside';
        }
        return { type: 'project', id: projId, position: pos };
      }
    }

    // Check label nav targets
    const labelEl = el.closest('[data-drag-label-name]');
    if (labelEl && dragged.type === 'task') {
      const labelName = labelEl.getAttribute('data-drag-label-name');
      return { type: 'label-target', id: labelName };
    }

    // Check filter nav targets
    const filterEl = el.closest('[data-drag-filter-id]');
    if (filterEl && dragged.type === 'filter') {
      const filterId = filterEl.getAttribute('data-drag-filter-id');
      if (dragged.id !== filterId) {
        const rect = filterEl.getBoundingClientRect();
        const pos = clientY - rect.top < rect.height * 0.5 ? 'top' : 'bottom';
        return { type: 'filter', id: filterId, position: pos };
      }
    }

    // Check task targets
    const taskEl = el.closest('[data-drag-task-id]');
    if (taskEl) {
      const taskId = taskEl.getAttribute('data-drag-task-id');
      if (dragged.type === 'project') {
        return { type: 'task-reassign', id: taskId };
      }
      if (dragged.type === 'label') {
        return { type: 'task-label', id: taskId };
      }
      if (dragged.type === 'task' && dragged.id !== taskId) {
        const rect = taskEl.getBoundingClientRect();
        const pos = clientY < rect.top + rect.height / 2 ? 'top' : 'bottom';
        return { type: 'task', id: taskId, position: pos };
      }
    }

    return null;
  };

  useEffect(() => {
    const handleWindowTouchMove = (e) => {
      if (!touchDragActiveRef.current) {
        if (touchHoldTimerRef.current && e.touches.length > 0) {
          const t = e.touches[0];
          const dist = Math.hypot(
            t.clientX - touchStartPosRef.current.x,
            t.clientY - touchStartPosRef.current.y
          );
          if (dist > 8) {
            clearTimeout(touchHoldTimerRef.current);
            touchHoldTimerRef.current = null;
          }
        }
        return;
      }

      if (e.cancelable) {
        e.preventDefault();
      }

      const touch = e.touches[0];
      setTouchDragPos({ x: touch.clientX, y: touch.clientY });

      const target = detectDropTarget(
        touch.clientX,
        touch.clientY,
        currentDraggedItemRef.current
      );
      currentDragOverRef.current = target;
      setDragOverTarget(target);
    };

    const handleWindowTouchEnd = (e) => {
      if (touchHoldTimerRef.current) {
        clearTimeout(touchHoldTimerRef.current);
        touchHoldTimerRef.current = null;
      }

      if (touchDragActiveRef.current) {
        if (e.cancelable) {
          e.preventDefault();
        }

        touchJustDraggedRef.current = true;
        setTimeout(() => {
          touchJustDraggedRef.current = false;
        }, 350);

        try {
          if (typeof navigator !== 'undefined' && navigator.vibrate) {
            navigator.vibrate(30);
          }
        } catch (_) {}

        const dragged = currentDraggedItemRef.current;
        const target = currentDragOverRef.current;

        if (executeDropRef.current) {
          executeDropRef.current(dragged, target);
        }

        touchDragActiveRef.current = false;
        setTouchDragActive(false);
        setTouchGhostItem(null);
        currentDraggedItemRef.current = null;
        currentDragOverRef.current = null;
        setDraggedItem(null);
        setDragOverTarget(null);
      }
    };

    window.addEventListener('touchmove', handleWindowTouchMove, { passive: false });
    window.addEventListener('touchend', handleWindowTouchEnd, { passive: false });
    window.addEventListener('touchcancel', handleWindowTouchEnd, { passive: false });

    return () => {
      window.removeEventListener('touchmove', handleWindowTouchMove);
      window.removeEventListener('touchend', handleWindowTouchEnd);
      window.removeEventListener('touchcancel', handleWindowTouchEnd);
    };
  }, []);

  useEffect(() => {
    if (touchDragActive) {
      document.body.classList.add('touch-dragging-active');
    } else {
      document.body.classList.remove('touch-dragging-active');
    }
    return () => {
      document.body.classList.remove('touch-dragging-active');
    };
  }, [touchDragActive]);

  // Sorting and Grouping state
  const [groupBy, setGroupBy] = useState(
    () => localStorage.getItem('nyd_group_by') || 'none'
  );
  const [sortBy, setSortBy] = useState(
    () => localStorage.getItem('nyd_sort_by') || 'default'
  );
  const [sortDirection, setSortDirection] = useState(
    () => localStorage.getItem('nyd_sort_dir') || 'asc'
  );
  const [showCompletedTasks, setShowCompletedTasks] = useState(
    () => localStorage.getItem('nyd_show_completed') === 'true'
  );
  const toggleShowCompletedTasks = () => {
    setShowCompletedTasks((prev) => {
      const next = !prev;
      localStorage.setItem('nyd_show_completed', String(next));
      return next;
    });
  };
  const [isViewMenuOpen, setIsViewMenuOpen] = useState(false);
  const [collapsedGroups, setCollapsedGroups] = useState(() => {
    try {
      return JSON.parse(localStorage.getItem('nyd_collapsed_groups') || '{}');
    } catch {
      return {};
    }
  });

  const workspaceMenuRef = useRef(null);
  const sidebarWorkspaceRef = useRef(null);
  const viewMenuRef = useRef(null);
  const viewMenuBtnRef = useRef(null);
  const labelSelectorRef = useRef(null);
  const labelTriggerBtnRef = useRef(null);
  const newTaskLabelSelectorRef = useRef(null);
  const newTaskLabelTriggerBtnRef = useRef(null);

  const [isLabelSelectorOpen, setIsLabelSelectorOpen] = useState(false);
  const [isNewTaskLabelSelectorOpen, setIsNewTaskLabelSelectorOpen] = useState(false);

  const [syncWatermark, setSyncWatermark] = useState(null);
  const [isSyncing, setIsSyncing] = useState(false);
  const [errorMessage, setErrorMessage] = useState('');
  const [completingTaskIds, setCompletingTaskIds] = useState(() => new Set());
  const [createdTaskIds, setCreatedTaskIds] = useState(() => new Set());
  const [editingTaskId, setEditingTaskId] = useState(() => {
    if (typeof window !== 'undefined') {
      const p = new URLSearchParams(window.location.search);
      return p.get('task') || null;
    }
    return null;
  });
  const [closingTask, setClosingTask] = useState(null);
  const closingTimerRef = useRef(null);
  const activeTaskRef = useRef(null);
  const editingTaskIdRef = useRef(editingTaskId);
  editingTaskIdRef.current = editingTaskId;

  const beginClosingTaskPanel = () => {
    if (editingTaskIdRef.current && activeTaskRef.current) {
      setClosingTask(activeTaskRef.current);
      if (closingTimerRef.current) clearTimeout(closingTimerRef.current);
      closingTimerRef.current = setTimeout(() => {
        setClosingTask(null);
        activeTaskRef.current = null;
        closingTimerRef.current = null;
      }, 300);
    } else {
      activeTaskRef.current = null;
    }
  };
  const [collapsedProjects, setCollapsedProjects] = useState(() => {
    try {
      return JSON.parse(localStorage.getItem('nyd_collapsed_projects') || '{}');
    } catch {
      return {};
    }
  });

  // Browser History & Back Navigation (phone & desktop back buttons)
  useEffect(() => {
    const isMobile = isMobileViewport();
    const url = new URL(window.location.href);
    const initialTask = url.searchParams.get('task');
    const initialView = url.searchParams.get('view') || currentView;

    if (window.history.state && window.history.state.view) {
      const s = window.history.state;
      setCurrentView(s.view);
      setEditingTaskId(s.taskId || null);
      if (isMobile) {
        setSidebarOpen(Boolean(s.sidebarOpen));
      }
    } else if (isMobile) {
      const rootUrl = new URL(window.location.href);
      rootUrl.searchParams.delete('task');
      window.history.replaceState(
        { view: initialView, taskId: null, sidebarOpen: true, isRoot: true },
        '',
        rootUrl.toString()
      );

      if (!initialTask) {
        window.history.pushState(
          { view: initialView, taskId: null, sidebarOpen: false },
          '',
          url.toString()
        );
        setSidebarOpen(false);
      } else {
        const viewUrl = new URL(window.location.href);
        viewUrl.searchParams.delete('task');
        window.history.pushState(
          { view: initialView, taskId: null, sidebarOpen: false },
          '',
          viewUrl.toString()
        );
        window.history.pushState(
          { view: initialView, taskId: initialTask, sidebarOpen: false },
          '',
          url.toString()
        );
        setEditingTaskId(initialTask);
        setSidebarOpen(false);
      }
    } else {
      window.history.replaceState(
        { view: initialView, taskId: initialTask || null, sidebarOpen: true },
        '',
        url.toString()
      );
      if (initialTask) {
        setEditingTaskId(initialTask);
      }
    }

    const handlePopState = (e) => {
      const isMobileNow = isMobileViewport();
      const state = e.state;

      if (!state || !state.taskId) {
        beginClosingTaskPanel();
        setEditingTaskId(null);
        if (isMobileNow) {
          setSidebarOpen(Boolean(state?.sidebarOpen));
        }
      } else {
        if (closingTimerRef.current) {
          clearTimeout(closingTimerRef.current);
          closingTimerRef.current = null;
        }
        setClosingTask(null);
        setEditingTaskId(state.taskId);
        if (isMobileNow) {
          setSidebarOpen(false);
        }
      }

      if (state && state.view) {
        setCurrentView(state.view);
      }
    };

    window.addEventListener('popstate', handlePopState);
    return () => {
      window.removeEventListener('popstate', handlePopState);
      if (closingTimerRef.current) clearTimeout(closingTimerRef.current);
    };
  }, []);

  // Handle mobile virtual keyboard appearance so active input is never covered
  useEffect(() => {
    if (typeof window === 'undefined' || !window.visualViewport) return;

    let scrollTimeout = null;
    const handleViewportResize = () => {
      const activeEl = document.activeElement;
      if (!activeEl) return;
      const tagName = activeEl.tagName?.toLowerCase();
      if (tagName === 'input' || tagName === 'textarea' || activeEl.isContentEditable) {
        if (scrollTimeout) clearTimeout(scrollTimeout);
        scrollTimeout = setTimeout(() => {
          const rect = activeEl.getBoundingClientRect();
          const vvHeight = window.visualViewport ? window.visualViewport.height : window.innerHeight;
          if (rect.bottom > vvHeight - 50 || rect.top < 0) {
            activeEl.scrollIntoView({ behavior: 'smooth', block: 'center' });
          }
        }, 120);
      }
    };

    window.visualViewport.addEventListener('resize', handleViewportResize);
    return () => {
      window.visualViewport.removeEventListener('resize', handleViewportResize);
      if (scrollTimeout) clearTimeout(scrollTimeout);
    };
  }, []);

  // Close floating menus when clicking outside
  useEffect(() => {
    const handleClickOutside = (e) => {
      if (
        workspaceMenuRef.current &&
        !workspaceMenuRef.current.contains(e.target)
      ) {
        setIsWorkspaceMenuOpen(false);
      }
      if (
        sidebarWorkspaceRef.current &&
        !sidebarWorkspaceRef.current.contains(e.target)
      ) {
        setIsSidebarWorkspaceOpen(false);
      }
      if (
        viewMenuRef.current &&
        !viewMenuRef.current.contains(e.target) &&
        viewMenuBtnRef.current &&
        !viewMenuBtnRef.current.contains(e.target)
      ) {
        setIsViewMenuOpen(false);
      }
      if (
        labelSelectorRef.current &&
        !labelSelectorRef.current.contains(e.target) &&
        labelTriggerBtnRef.current &&
        !labelTriggerBtnRef.current.contains(e.target)
      ) {
        setIsLabelSelectorOpen(false);
      }
      if (
        newTaskLabelSelectorRef.current &&
        !newTaskLabelSelectorRef.current.contains(e.target) &&
        newTaskLabelTriggerBtnRef.current &&
        !newTaskLabelTriggerBtnRef.current.contains(e.target)
      ) {
        setIsNewTaskLabelSelectorOpen(false);
      }
    };
    document.addEventListener('mousedown', handleClickOutside);
    return () => document.removeEventListener('mousedown', handleClickOutside);
  }, []);

  const toggleProjectCollapse = (projectId, e) => {
    if (e) e.stopPropagation();
    setCollapsedProjects((prev) => {
      const updated = { ...prev, [projectId]: !prev[projectId] };
      localStorage.setItem('nyd_collapsed_projects', JSON.stringify(updated));
      return updated;
    });
  };

  const handleSelectTask = (taskId) => {
    if (touchJustDraggedRef.current) return;
    if (editingTaskId === taskId) return;

    if (closingTimerRef.current) {
      clearTimeout(closingTimerRef.current);
      closingTimerRef.current = null;
    }
    setClosingTask(null);
    setEditingTaskId(taskId);

    const isMobile = isMobileViewport();
    const url = new URL(window.location.href);
    url.searchParams.set('task', taskId);
    if (currentView) {
      url.searchParams.set('view', currentView);
    }

    if (isMobile) {
      window.history.pushState(
        { view: currentView, taskId: taskId, sidebarOpen: false },
        '',
        url.toString()
      );
    } else {
      window.history.replaceState(
        { view: currentView, taskId: taskId, sidebarOpen: sidebarOpen },
        '',
        url.toString()
      );
    }
  };

  const handleCloseTaskDetail = () => {
    setIsLabelSelectorOpen(false);
    beginClosingTaskPanel();
    setEditingTaskId(null);

    const isMobile = isMobileViewport();
    const url = new URL(window.location.href);
    url.searchParams.delete('task');

    if (isMobile && window.history.state && window.history.state.taskId) {
      window.history.back();
    } else {
      window.history.replaceState(
        { view: currentView, taskId: null, sidebarOpen: isMobile ? false : sidebarOpen },
        '',
        url.toString()
      );
    }
  };

  const handleNavigate = (viewId) => {
    setCurrentView(viewId);
    setSelectedTaskIds(new Set());
    lastSelectedTaskIdRef.current = null;
    if (viewId !== 'search' && searchQuery) {
      setSearchQuery('');
    }
    beginClosingTaskPanel();
    setEditingTaskId(null);

    const isMobile = isMobileViewport();
    const url = new URL(window.location.href);
    url.searchParams.set('view', viewId);
    url.searchParams.delete('task');

    if (isMobile) {
      setSidebarOpen(false);
      if (window.history.state?.sidebarOpen && !window.history.state?.isRoot) {
        window.history.replaceState(
          { view: viewId, taskId: null, sidebarOpen: false },
          '',
          url.toString()
        );
      } else {
        window.history.pushState(
          { view: viewId, taskId: null, sidebarOpen: false },
          '',
          url.toString()
        );
      }
    } else {
      window.history.pushState(
        { view: viewId, taskId: null, sidebarOpen: sidebarOpen },
        '',
        url.toString()
      );
    }
  };

  const handleToggleSidebar = () => {
    const isMobile = isMobileViewport();
    if (isMobile) {
      if (!sidebarOpen) {
        setSidebarOpen(true);
        const url = new URL(window.location.href);
        url.searchParams.set('view', currentView);
        url.searchParams.delete('task');
        window.history.pushState(
          { view: currentView, taskId: null, sidebarOpen: true },
          '',
          url.toString()
        );
      } else {
        if (window.history.state?.sidebarOpen && !window.history.state?.isRoot) {
          window.history.back();
        } else {
          setSidebarOpen(false);
        }
      }
    } else {
      setSidebarOpen((v) => !v);
    }
  };

  const handleCloseMobileSidebar = () => {
    if (!isMobileViewport()) return;
    if (window.history.state?.sidebarOpen && !window.history.state?.isRoot) {
      window.history.back();
    } else {
      setSidebarOpen(false);
    }
  };

  const updateGroupBy = (val) => {
    setGroupBy(val);
    localStorage.setItem('nyd_group_by', val);
  };

  const updateSortBy = (val) => {
    setSortBy(val);
    localStorage.setItem('nyd_sort_by', val);
  };

  const toggleSortDirection = (val) => {
    setSortDirection(val);
    localStorage.setItem('nyd_sort_dir', val);
  };

  const toggleGroupCollapse = (groupKey) => {
    setCollapsedGroups((prev) => {
      const updated = { ...prev, [groupKey]: !prev[groupKey] };
      localStorage.setItem('nyd_collapsed_groups', JSON.stringify(updated));
      return updated;
    });
  };

  // Inline Quick Add Task state
  const [isAddingTask, setIsAddingTask] = useState(false);
  const [newTaskTitle, setNewTaskTitle] = useState('');
  const [newTaskDesc, setNewTaskDesc] = useState('');
  const [newTaskPriority, setNewTaskPriority] = useState(4);
  const [newTaskProject, setNewTaskProject] = useState('');
  const [newTaskLabels, setNewTaskLabels] = useState([]);
  const [newTaskDueDate, setNewTaskDueDate] = useState('');

  const handleToggleNewTaskLabel = (labelName) => {
    setNewTaskLabels((prev) => {
      const current = Array.isArray(prev) ? prev : [];
      return current.includes(labelName)
        ? current.filter((l) => l !== labelName)
        : [...current, labelName];
    });
  };

  // Add Project Dialog
  const [showAddProjectModal, setShowAddProjectModal] = useState(false);
  const [newProjectName, setNewProjectName] = useState('');
  const [newProjectDesc, setNewProjectDesc] = useState('');
  const [newProjectParent, setNewProjectParent] = useState('');
  const [newProjectColor, setNewProjectColor] = useState(PROJECT_COLORS[0]);

  // Edit Project Dialog
  const [editingProject, setEditingProject] = useState(null);
  const [editProjectName, setEditProjectName] = useState('');
  const [editProjectDesc, setEditProjectDesc] = useState('');
  const [editProjectParent, setEditProjectParent] = useState('');
  const [editProjectColor, setEditProjectColor] = useState(PROJECT_COLORS[0]);

  // Custom Project Colors
  const [projectColors, setProjectColors] = useState(() => {
    try {
      const parsed = JSON.parse(localStorage.getItem('nyd_project_colors') || '{}');
      if (typeof window !== 'undefined') {
        window.__nyd_project_colors = parsed;
      }
      return parsed;
    } catch {
      return {};
    }
  });

  const handleSetProjectColor = (projectId, color) => {
    setProjectColors((prev) => {
      const next = { ...prev, [projectId]: color };
      try {
        localStorage.setItem('nyd_project_colors', JSON.stringify(next));
      } catch {}
      if (typeof window !== 'undefined') {
        window.__nyd_project_colors = next;
      }
      return next;
    });
  };

  // Settings / Connection Modal
  const [showSettingsModal, setShowSettingsModal] = useState(false);

  // API Client instance
  const client = useMemo(() => {
    return new NydApiClient({
      baseUrl: serverUrl,
      apiToken,
      userId,
    });
  }, [serverUrl, apiToken, userId]);

  // Load Data
  const latestLoadIdRef = useRef(0);
  const loadData = async () => {
    const loadId = ++latestLoadIdRef.current;
    try {
      if (backendMode === 'bridge') {
        // Query local python bridge running NydClient uniffi bindings
        const res = await fetch(`${bridgeUrl}/api/snapshot`);
        if (!res.ok) throw new Error(`Bridge HTTP ${res.status}`);
        const data = await res.json();
        if (loadId !== latestLoadIdRef.current) return;
        setTasks(data.tasks || []);
        setProjects(data.projects || []);
        setWorkspaceLabels(data.labels || []);
        setWorkspaceFilters(data.filters || []);
        setSyncWatermark(data.info?.lastSeenSeq || 0);
        setWorkspaceMeta({
          name: 'Local Bridge Replica',
          id: data.info?.workspaceId,
          dirtyCount: data.info?.dirtyCount,
          dbPath: data.info?.dbPath,
        });
        if (data.workspaces && data.workspaces.length > 0) {
          setWorkspacesList(data.workspaces);
        } else {
          setWorkspacesList([
            { id: data.info?.workspaceId || workspaceId, name: 'Local Bridge Replica' },
          ]);
        }
      } else {
        if (!workspaceId) return;
        // Direct nyd-server API (GraphQL snapshot)
        const viewEntries = Object.entries(BUILT_IN_VIEW_FILTERS);
        const viewQueries = viewEntries.map(([, q]) => q);
        const data = await client.fetchWorkspaceSnapshot(workspaceId, effectiveTzOffset, viewQueries);
        if (loadId !== latestLoadIdRef.current) return;
        if (data?.workspace) {
          setWorkspaceMeta(data.workspace);
          setWorkspaceLabels(data.workspace.labels || []);
          setWorkspaceFilters(data.workspace.filters || []);
          if (Array.isArray(data.workspace.filterCounts)) {
            const nextCounts = {};
            viewEntries.forEach(([key], idx) => {
              nextCounts[key] = data.workspace.filterCounts[idx] ?? 0;
            });
            setViewCounts(nextCounts);
          }
          if (data.workspace.currentSeq !== undefined) {
            setSyncWatermark(data.workspace.currentSeq);
          }
          const mappedTasks = (data.workspace.tasks?.nodes || [])
            .filter((t) => !t.deleted)
            .map(mapTaskNode);
          skipNextCountRefreshRef.current = true;
          setTasks(mappedTasks);
          if (data.workspace.deletedTasks) {
            setDeletedTasks(data.workspace.deletedTasks.map(mapTaskNode));
          }
          setProjects(data.workspace.projects?.nodes || []);
        }

        if (data?.me) {
          setCurrentUser(normalizeUser(data.me));
        }

        if (data?.me?.workspaces?.nodes) {
          setWorkspacesList(data.me.workspaces.nodes);
        } else if (data?.workspace) {
          setWorkspacesList((prev) => {
            if (!prev.some((w) => w.id === data.workspace.id)) {
              return [{ id: data.workspace.id, name: data.workspace.name }, ...prev];
            }
            return prev;
          });
        }
      }
    } catch (err) {
      if (loadId === latestLoadIdRef.current) {
        const isConnErr = err.message && (
          err.message.includes('Failed to fetch') ||
          err.message.includes('NetworkError') ||
          err.message.includes('Failed to connect')
        );
        if (isConnErr) {
          setErrorMessage(`Cannot connect to NotYetDone server at ${serverUrl}. Please check connection.`);
          setServerConnectionError(`Cannot connect to NotYetDone server at ${serverUrl}.`);
        } else {
          setErrorMessage(err.message || String(err));
          if (err.message && (err.message.includes('401') || err.message.toLowerCase().includes('unauthorized'))) {
            setApiToken('');
            setUserId('');
            setWorkspaceId('');
            setCurrentUser(null);
            localStorage.removeItem('nyd_token');
            localStorage.removeItem('nyd_user');
            localStorage.removeItem('nyd_ws');
            checkAuthInitial();
          }
        }
      }
    }
  };

  const checkAuthInitial = async (explicitToken) => {
    if (backendMode === 'bridge' && (!isEmbedded || bridgeUrl === '')) {
      setAuthStatus({ loading: false, needsSetup: false, userCount: 1, allowRegistration: true });
      setServerConnectionError(null);
      return;
    }
    setAuthStatus((prev) => ({ ...prev, loading: true }));
    if (isEmbedded || !localStorage.getItem('nyd_cli_mode')) {
      try {
        const probe = await fetch('/api/snapshot');
        if (probe.ok) {
          setBridgeUrl('');
          setBackendMode('bridge');
          setAuthStatus({ loading: false, needsSetup: false, userCount: 1, allowRegistration: true });
          setServerConnectionError(null);
          return;
        }
      } catch {
        // Not a local CLI bridge server; fall through to standard server auth check.
      }
      if (isEmbedded && backendMode === 'bridge') {
        setBackendMode('server');
      }
    }
    try {
      let status;
      try {
        status = await client.getAuthStatus();
        setServerConnectionError(null);
      } catch (connErr) {
        const isConn = connErr.message && (
          connErr.message.includes('Failed to fetch') ||
          connErr.message.includes('NetworkError') ||
          connErr.message.includes('ECONNREFUSED')
        );
        if (isConn) {
          setServerConnectionError(`Cannot reach NotYetDone server at ${serverUrl}. Please ensure the server is running.`);
        }
        status = { needs_setup: false, user_count: 0, allow_registration: false };
      }

      const needsSetup = Boolean(status?.needs_setup);

      const effectiveToken = explicitToken !== undefined
        ? explicitToken
        : (localStorage.getItem('nyd_token') || apiToken || '');

      if (effectiveToken) {
        try {
          const authClient = new NydApiClient({ baseUrl: serverUrl, apiToken: effectiveToken });
          const meData = await authClient.getMe();
          if (meData?.user) {
            const norm = normalizeUser(meData.user);
            setCurrentUser(norm);
            setUserId(norm.id);
            setServerConnectionError(null);
            const ws = norm.default_workspace_id || (meData.workspaces && meData.workspaces[0]?.id) || '';
            if (ws) {
              setWorkspaceId(ws);
              localStorage.setItem('nyd_ws', ws);
            }
            setAuthStatus({
              loading: false,
              needsSetup: false,
              userCount: status.total_users ?? status.user_count ?? 1,
              allowRegistration: Boolean(status?.allow_registration),
            });
            // Immediately sync status and tasks on first load!
            loadData();
            return;
          }
        } catch (e) {
          const isConn = e.message && (
            e.message.includes('Failed to fetch') ||
            e.message.includes('NetworkError') ||
            e.message.includes('ECONNREFUSED')
          );
          if (isConn) {
            setServerConnectionError(`Cannot reach NotYetDone server at ${serverUrl}.`);
          } else {
            console.warn('Stored token invalid, clearing session:', e);
            setApiToken('');
            setUserId('');
            setWorkspaceId('');
            setCurrentUser(null);
            localStorage.removeItem('nyd_token');
            localStorage.removeItem('nyd_user');
            localStorage.removeItem('nyd_ws');
          }
        }
      }

      const allowReg = Boolean(status?.allow_registration);
      setAuthStatus({
        loading: false,
        needsSetup,
        userCount: status.total_users ?? status.user_count ?? 0,
        allowRegistration: allowReg,
      });
      if (needsSetup) {
        setAuthScreenTab('setup');
      } else if (!allowReg && authScreenTab === 'signup') {
        setAuthScreenTab('login');
      } else if (authScreenTab !== 'signup') {
        setAuthScreenTab('login');
      }
    } catch (err) {
      console.error('Auth status check error:', err);
      setAuthStatus({ loading: false, needsSetup: false, userCount: 0, allowRegistration: false });
    }
  };

  useEffect(() => {
    checkAuthInitial();
  }, [serverUrl, backendMode]);

  useEffect(() => {
    if (backendMode === 'bridge') {
      loadData();
      const interval = setInterval(loadData, 8000);
      return () => clearInterval(interval);
    }

    if (!workspaceId || (!apiToken && !userId)) {
      return;
    }

    loadData();

    // Real-time GraphQL subscription for workspace events
    const unsub = client.subscribeWorkspaceEvents(
      workspaceId,
      (event) => {
        if (event?.currentSeq !== undefined && event.currentSeq !== null) {
          setSyncWatermark(event.currentSeq);
        }
        // Immediate refresh on live workspace mutations from any client
        loadData();
      },
      (err) => {
        console.warn('GraphQL subscription notification error:', err);
      }
    );

    // Fallback slow heartbeat (every 60s) to keep watermarks fresh in idle tabs
    const heartbeat = setInterval(loadData, 60000);

    // Window focus refresh in case user switched tabs while offline
    const onFocus = () => loadData();
    window.addEventListener('focus', onFocus);

    return () => {
      unsub();
      clearInterval(heartbeat);
      window.removeEventListener('focus', onFocus);
    };
  }, [backendMode, client, workspaceId, apiToken, userId, bridgeUrl]);

  // Manual Trigger Sync
  const handleSync = async () => {
    setIsSyncing(true);
    try {
      if (backendMode === 'bridge') {
        const res = await fetch(`${bridgeUrl}/api/sync`, { method: 'POST' });
        if (!res.ok) throw new Error(`Bridge sync failed: ${res.statusText}`);
        const data = await res.json();
        setSyncWatermark(data.lastSeenSeq);
      } else {
        const seq = await client.probeWorkspaceWatermark(workspaceId);
        if (seq !== null) setSyncWatermark(seq);
      }
      await loadData();
    } catch (err) {
      setErrorMessage(err.message);
    } finally {
      setIsSyncing(false);
    }
  };

  // User Authentication & Signup handlers
  const handleSignupSubmit = async (e) => {
    e.preventDefault();
    if (!authForm.username.trim()) {
      setAuthError('Username is required');
      return;
    }
    if (authStatus.allowRegistration === false) {
      setAuthError('User self-registration is disabled on this server. Contact an administrator.');
      return;
    }
    setAuthLoading(true);
    setAuthError(null);
    try {
      const res = await client.signupUser({
        username: authForm.username.trim(),
        displayName: authForm.displayName.trim() || undefined,
        email: authForm.email.trim() || undefined,
        tokenName: 'web-session',
      });
      const newToken = res.api_token;
      const newUserId = res.user.id;
      const newWsId = res.default_workspace.id;

      setApiToken(newToken);
      setUserId(newUserId);
      setWorkspaceId(newWsId);
      setCurrentUser(normalizeUser(res.user));

      localStorage.setItem('nyd_token', newToken);
      localStorage.setItem('nyd_user', newUserId);
      localStorage.setItem('nyd_ws', newWsId);

      setShowAuthModal(false);
      setAuthForm({ username: '', displayName: '', email: '', token: '' });
      setTokenRevealModal({
        token: newToken,
        username: res.user.username,
        title: 'Account created successfully!',
      });
      loadData();
    } catch (err) {
      setAuthError(err.message || 'Signup failed');
    } finally {
      setAuthLoading(false);
    }
  };

  const handleSwitchUserSubmit = async (e) => {
    e.preventDefault();
    const token = authForm.token.trim();
    if (!token) {
      setAuthError('Please enter an API token');
      return;
    }
    setAuthLoading(true);
    setAuthError(null);
    try {
      const tempClient = new NydApiClient({ baseUrl: serverUrl, apiToken: token });
      const meData = await tempClient.getMe();
      const meUser = meData.user;
      const wsId = meUser.default_workspace_id || (meData.workspaces?.[0]?.id) || workspaceId;

      setApiToken(token);
      setUserId(meUser.id);
      setWorkspaceId(wsId);
      setCurrentUser(normalizeUser(meUser));

      localStorage.setItem('nyd_token', token);
      localStorage.setItem('nyd_user', meUser.id);
      localStorage.setItem('nyd_ws', wsId);

      setShowAuthModal(false);
      setAuthForm({ username: '', displayName: '', email: '', token: '' });
      loadData();
    } catch (err) {
      setAuthError(err.message || 'Failed to authenticate with token');
    } finally {
      setAuthLoading(false);
    }
  };

  const handleAuthScreenLogin = async (e) => {
    e.preventDefault();
    setAuthScreenLoading(true);
    setAuthScreenError(null);
    try {
      const res = await client.loginUser({
        username: authScreenForm.username.trim(),
        password: authScreenForm.password,
        tokenName: 'web-session',
      });
      const token = res.api_token;
      const user = res.user;
      const wsId = res.default_workspace.id;

      setApiToken(token);
      setUserId(user.id);
      setWorkspaceId(wsId);
      setCurrentUser(normalizeUser(user));

      localStorage.setItem('nyd_token', token);
      localStorage.setItem('nyd_user', user.id);
      localStorage.setItem('nyd_ws', wsId);

      setAuthScreenForm({ username: '', password: '', displayName: '', email: '', token: '' });
      loadData();
    } catch (err) {
      setAuthScreenError(err.message || 'Login failed');
    } finally {
      setAuthScreenLoading(false);
    }
  };

  const handleAuthScreenSignup = async (e) => {
    e.preventDefault();
    if (!authScreenForm.username.trim()) {
      setAuthScreenError('Username is required');
      return;
    }
    if (!authStatus.needsSetup && authStatus.allowRegistration === false) {
      setAuthScreenError('User self-registration is disabled on this server. Contact an administrator.');
      return;
    }
    setAuthScreenLoading(true);
    setAuthScreenError(null);
    try {
      const res = await client.signupUser({
        username: authScreenForm.username.trim(),
        password: authScreenForm.password,
        displayName: authScreenForm.displayName.trim() || undefined,
        email: authScreenForm.email.trim() || undefined,
        tokenName: 'web-session',
      });
      const token = res.api_token;
      const user = res.user;
      const wsId = res.default_workspace.id;

      setApiToken(token);
      setUserId(user.id);
      setWorkspaceId(wsId);
      setCurrentUser(normalizeUser(user));

      localStorage.setItem('nyd_token', token);
      localStorage.setItem('nyd_user', user.id);
      localStorage.setItem('nyd_ws', wsId);

      setAuthScreenForm({ username: '', password: '', displayName: '', email: '', token: '' });
      setTokenRevealModal({
        token,
        username: user.username,
        title: user.is_admin ? 'Administrator Account Created!' : 'Account Created Successfully!',
      });
      loadData();
    } catch (err) {
      setAuthScreenError(err.message || 'Registration failed');
    } finally {
      setAuthScreenLoading(false);
    }
  };

  const handleAuthScreenToken = async (e) => {
    e.preventDefault();
    const tok = authScreenForm.token.trim();
    if (!tok) {
      setAuthScreenError('Please enter a Bearer token');
      return;
    }
    setAuthScreenLoading(true);
    setAuthScreenError(null);
    try {
      const res = await client.loginUser({ token: tok });
      const user = res.user;
      const wsId = res.default_workspace.id;

      setApiToken(tok);
      setUserId(user.id);
      setWorkspaceId(wsId);
      setCurrentUser(normalizeUser(user));

      localStorage.setItem('nyd_token', tok);
      localStorage.setItem('nyd_user', user.id);
      localStorage.setItem('nyd_ws', wsId);

      setAuthScreenForm({ username: '', password: '', displayName: '', email: '', token: '' });
      loadData();
    } catch (err) {
      setAuthScreenError(err.message || 'Token authentication failed');
    } finally {
      setAuthScreenLoading(false);
    }
  };

  const handleLogout = () => {
    localStorage.removeItem('nyd_token');
    localStorage.removeItem('nyd_user');
    localStorage.removeItem('nyd_ws');
    setApiToken('');
    setUserId('');
    setWorkspaceId('');
    setCurrentUser(null);
    setShowAuthModal(false);
    setShowAdminModal(false);
    setTasks([]);
    checkAuthInitial('');
  };

  // Admin User Management handlers
  const fetchAdminConfig = async () => {
    setAdminConfigLoading(true);
    try {
      const cfg = await client.adminGetConfig();
      setAdminConfig({
        allowRegistration: Boolean(cfg.allow_registration),
      });
    } catch (err) {
      console.warn('Failed to load server admin config:', err);
    } finally {
      setAdminConfigLoading(false);
    }
  };

  const handleToggleRegistration = async (newAllowed) => {
    setAdminConfigLoading(true);
    setAdminConfigSuccess(false);
    try {
      const res = await client.adminUpdateConfig({ allowRegistration: newAllowed });
      setAdminConfig({
        allowRegistration: Boolean(res.allow_registration),
      });
      setAdminConfigSuccess(true);
      setTimeout(() => setAdminConfigSuccess(false), 3000);
      setAuthStatus((prev) => ({ ...prev, allowRegistration: Boolean(res.allow_registration) }));
    } catch (err) {
      alert(err.message || 'Failed to update server configuration');
    } finally {
      setAdminConfigLoading(false);
    }
  };

  const fetchAdminUsers = async () => {
    setAdminLoading(true);
    setAdminError(null);
    try {
      const users = await client.adminListUsers();
      setAdminUsers(users);
      fetchAdminConfig();
    } catch (err) {
      setAdminError(err.message || 'Failed to load users');
    } finally {
      setAdminLoading(false);
    }
  };

  const handleAdminToggleAdmin = async (targetUser) => {
    setAdminActionLoading(true);
    try {
      await client.adminUpdateUser(targetUser.id, { isAdmin: !targetUser.is_admin });
      await fetchAdminUsers();
      if (targetUser.id === currentUser?.id) {
        loadData();
      }
    } catch (err) {
      alert(err.message || 'Failed to update admin role');
    } finally {
      setAdminActionLoading(false);
    }
  };

  const handleAdminToggleActive = async (targetUser) => {
    const nextActive = !targetUser.is_active;
    if (!nextActive && !confirm(`Are you sure you want to suspend account "${targetUser.username}"?`)) {
      return;
    }
    setAdminActionLoading(true);
    try {
      await client.adminUpdateUser(targetUser.id, { isActive: nextActive });
      await fetchAdminUsers();
    } catch (err) {
      alert(err.message || 'Failed to update active state');
    } finally {
      setAdminActionLoading(false);
    }
  };

  const handleAdminDeleteUser = async (targetUser) => {
    if (!confirm(`Are you sure you want to permanently delete user "${targetUser.username}"?`)) {
      return;
    }
    setAdminActionLoading(true);
    try {
      await client.adminDeleteUser(targetUser.id);
      await fetchAdminUsers();
    } catch (err) {
      alert(err.message || 'Failed to delete user');
    } finally {
      setAdminActionLoading(false);
    }
  };

  const handleAdminIssueToken = async (targetUser) => {
    setAdminActionLoading(true);
    try {
      const tok = await client.adminCreateUserToken(targetUser.id, 'admin-issued');
      setTokenRevealModal({
        token: tok.api_token,
        username: targetUser.username,
        title: `New API Token for ${targetUser.username}`,
      });
      await fetchAdminUsers();
    } catch (err) {
      alert(err.message || 'Failed to issue token');
    } finally {
      setAdminActionLoading(false);
    }
  };

  const handleAdminSetPasswordSubmit = async (e) => {
    e.preventDefault();
    if (!adminPasswordModalUser || !adminPasswordInput.trim()) return;
    setAdminPasswordLoading(true);
    setAdminPasswordError(null);
    try {
      await client.adminSetUserPassword(adminPasswordModalUser.id, adminPasswordInput.trim());
      const uname = adminPasswordModalUser.username;
      setAdminPasswordModalUser(null);
      setAdminPasswordInput('');
      alert(`Password for user @${uname} has been updated.`);
    } catch (err) {
      setAdminPasswordError(err.message || 'Failed to update password');
    } finally {
      setAdminPasswordLoading(false);
    }
  };

  const handleSelfChangePasswordSubmit = async (e) => {
    e.preventDefault();
    if (!passwordForm.newPassword) {
      setPasswordMsg({ type: 'error', text: 'New password is required.' });
      return;
    }
    if (passwordForm.newPassword !== passwordForm.confirmPassword) {
      setPasswordMsg({ type: 'error', text: 'New passwords do not match.' });
      return;
    }
    setPasswordLoading(true);
    setPasswordMsg(null);
    try {
      await client.changePassword({
        currentPassword: passwordForm.currentPassword || undefined,
        newPassword: passwordForm.newPassword,
      });
      setPasswordMsg({ type: 'success', text: 'Password successfully updated!' });
      setPasswordForm({ currentPassword: '', newPassword: '', confirmPassword: '' });
    } catch (err) {
      setPasswordMsg({ type: 'error', text: err.message || 'Failed to change password' });
    } finally {
      setPasswordLoading(false);
    }
  };

  const handleAdminCreateUserSubmit = async (e) => {
    e.preventDefault();
    if (!adminNewUserForm.username.trim()) return;
    setAdminActionLoading(true);
    try {
      const res = await client.adminCreateUser({
        username: adminNewUserForm.username.trim(),
        password: adminNewUserForm.password.trim() || undefined,
        displayName: adminNewUserForm.displayName.trim() || undefined,
        email: adminNewUserForm.email.trim() || undefined,
        isAdmin: adminNewUserForm.isAdmin,
      });
      setAdminNewUserOpen(false);
      setAdminNewUserForm({ username: '', password: '', displayName: '', email: '', isAdmin: false });
      await fetchAdminUsers();
      setTokenRevealModal({
        token: res.api_token,
        username: res.user.username,
        title: `User created! API Token for ${res.user.username}`,
      });
    } catch (err) {
      alert(err.message || 'Failed to create user');
    } finally {
      setAdminActionLoading(false);
    }
  };

  const canManageWorkspaceMembers = useMemo(() => {
    if (currentUser?.isAdmin) return true;
    const currentWs = workspacesList.find((w) => w.id === workspaceId);
    const rawRole = workspaceMeta?.role || currentWs?.role || '';
    const role = String(rawRole).toLowerCase();
    return role === 'owner' || role === 'admin';
  }, [currentUser, workspacesList, workspaceId, workspaceMeta]);

  const canEditWorkspace = useMemo(() => {
    if (currentUser?.isAdmin) return true;
    const currentWs = workspacesList.find((w) => w.id === workspaceId);
    const rawRole = workspaceMeta?.role || currentWs?.role || '';
    const role = String(rawRole).toLowerCase();
    if (!role) return true;
    return role !== 'viewer';
  }, [currentUser, workspacesList, workspaceId, workspaceMeta]);

  const fetchWorkspaceMembers = async (targetWsId = workspaceId) => {
    if (!targetWsId) return;
    setLoadingMembers(true);
    setMemberActionError(null);
    try {
      const list = await client.listWorkspaceMembers(targetWsId);
      setWorkspaceMembers(Array.isArray(list) ? list : []);
    } catch (err) {
      setMemberActionError(err.message || 'Failed to load workspace members');
    } finally {
      setLoadingMembers(false);
    }
  };

  const handleOpenWorkspaceMembersModal = async () => {
    setMemberActionError(null);
    setMemberActionSuccess(null);
    setInviteForm({ identifier: '', role: 'Editor' });
    setShowWorkspaceMembersModal(true);
    await fetchWorkspaceMembers();
  };

  const handleInviteMember = async (e) => {
    e?.preventDefault();
    if (!inviteForm.identifier.trim()) return;
    setIsInvitingMember(true);
    setMemberActionError(null);
    setMemberActionSuccess(null);
    try {
      const newMember = await client.inviteWorkspaceMember(workspaceId, {
        identifier: inviteForm.identifier.trim(),
        role: inviteForm.role,
      });
      setMemberActionSuccess(`Added @${newMember.username} (${newMember.display_name}) as ${newMember.role}`);
      setInviteForm({ identifier: '', role: 'Editor' });
      await fetchWorkspaceMembers();
    } catch (err) {
      setMemberActionError(err.message || 'Failed to add member to workspace');
    } finally {
      setIsInvitingMember(false);
    }
  };

  const handleUpdateMemberRole = async (targetUserId, newRole) => {
    setMemberActionError(null);
    setMemberActionSuccess(null);
    try {
      const updated = await client.updateWorkspaceMemberRole(workspaceId, targetUserId, newRole);
      setMemberActionSuccess(`Updated role for @${updated.username} to ${updated.role}`);
      await fetchWorkspaceMembers();
    } catch (err) {
      setMemberActionError(err.message || 'Failed to update member role');
    }
  };

  const handleRemoveMember = async (member) => {
    const isSelf = member.user_id === currentUser?.id || member.username === currentUser?.username;
    const confirmMsg = isSelf
      ? 'Are you sure you want to leave this workspace?'
      : `Are you sure you want to remove @${member.username} from this workspace?`;
    if (!window.confirm(confirmMsg)) return;

    setMemberActionError(null);
    setMemberActionSuccess(null);
    try {
      await client.removeWorkspaceMember(workspaceId, member.user_id);
      setMemberActionSuccess(isSelf ? 'You have left the workspace.' : `@${member.username} was removed.`);
      if (isSelf) {
        setShowWorkspaceMembersModal(false);
        await loadData();
      } else {
        await fetchWorkspaceMembers();
      }
    } catch (err) {
      setMemberActionError(err.message || 'Failed to remove member');
    }
  };

  // Toggle Task Completion
  const handleToggleComplete = async (task) => {
    if (!canEditWorkspace) return;
    const nextCompleted = !task.isCompleted;

    if (nextCompleted) {
      setCompletingTaskIds((prev) => new Set([...prev, task.id]));
      setTimeout(() => {
        setCompletingTaskIds((prev) => {
          const next = new Set(prev);
          next.delete(task.id);
          return next;
        });
      }, 500);
    } else {
      setCompletingTaskIds((prev) => {
        const next = new Set(prev);
        next.delete(task.id);
        return next;
      });
    }

    // Optimistic UI update (for non-recurring tasks)
    if (!task.recurrence) {
      setTasks((prev) =>
        prev.map((t) =>
          t.id === task.id
            ? { ...t, isCompleted: nextCompleted, status: nextCompleted ? 'Done' : 'Todo' }
            : t
        )
      );
    }

    try {
      if (backendMode === 'bridge') {
        await fetch(`${bridgeUrl}/api/tasks/${task.id}`, {
          method: 'PATCH',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ isCompleted: nextCompleted, status: nextCompleted ? 'Done' : 'Todo' }),
        });
      } else {
        const updated = await client.updateTask(workspaceId, task.id, {
          status: nextCompleted ? 'Done' : 'Todo',
        });
        if (updated) {
          setTasks((prev) =>
            prev.map((t) =>
              t.id === task.id
                ? {
                    ...t,
                    status: updated.status,
                    isCompleted: updated.isCompleted,
                    dueDate: updated.dueDate,
                    due: updated.due || null,
                    recurrence: updated.recurrence !== undefined ? updated.recurrence : t.recurrence,
                    deadline: updated.deadline?.date || null,
                    updatedAt: updated.updatedAt || t.updatedAt,
                  }
                : t
            )
          );
        }
      }
      if (task.recurrence) {
        await loadData();
      }
    } catch (err) {
      setErrorMessage(err.message);
      loadData();
    }
  };

  // Generic Task Creation helper used by both inline task editor and AddTaskModal
  const createTaskGeneric = async ({
    title,
    description = '',
    priority = 4,
    projectId = null,
    dueDate = null,
    labels = [],
  }) => {
    if (!canEditWorkspace) return null;
    const titleVal = title.trim();
    if (!titleVal) return null;
    const descVal = description.trim();
    const prioVal = priority;
    const dueVal = dueDate || null;
    const labelsList = Array.isArray(labels)
      ? labels
      : typeof labels === 'string'
      ? labels.split(',').map((l) => l.trim()).filter(Boolean)
      : [];
    const targetProj = projectId || null;

    try {
      let created = null;
      if (backendMode === 'bridge') {
        const res = await fetch(`${bridgeUrl}/api/tasks`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            title: titleVal,
            description: descVal,
            priority: prioVal,
            projectId: targetProj,
            dueDate: dueVal,
            labels: labelsList,
          }),
        });
        if (!res.ok) throw new Error('Failed to create task via bridge');
        created = await res.json();
      } else {
        created = await client.createTask(workspaceId, {
          title: titleVal,
          description: descVal,
          priority: prioVal,
          projectId: targetProj,
          dueDate: dueVal,
          labels: labelsList,
        });
      }

      if (created && created.id) {
        setCreatedTaskIds((prev) => new Set([...prev, created.id]));
        setTasks((prev) => {
          if (prev.some((t) => t.id === created.id)) return prev;
          const optimisticTask = {
            id: created.id,
            title: created.title || titleVal,
            description: created.description || descVal,
            priority: created.priority || prioVal,
            projectId: created.projectId || targetProj,
            projectName: projects.find((p) => p.id === (created.projectId || targetProj))?.name || '',
            dueDate: created.dueDate || dueVal,
            labels: created.labels || labelsList,
            isCompleted: false,
            createdAt: created.createdAt || new Date().toISOString(),
            updatedAt: created.updatedAt || new Date().toISOString(),
          };
          return [optimisticTask, ...prev];
        });
        setTimeout(() => {
          setCreatedTaskIds((prev) => {
            const next = new Set(prev);
            next.delete(created.id);
            return next;
          });
        }, 1200);
      }

      loadData();
      return created;
    } catch (err) {
      setErrorMessage(err.message);
      throw err;
    }
  };

  // Create Task (inline form in MainContent or composer)
  const handleCreateTask = async (dataOrEvent) => {
    if (dataOrEvent && dataOrEvent.preventDefault) {
      dataOrEvent.preventDefault();
    }
    if (!canEditWorkspace) return;

    const isDataObj = dataOrEvent && typeof dataOrEvent === 'object' && !('preventDefault' in dataOrEvent);
    const titleVal = (isDataObj ? dataOrEvent.title : newTaskTitle) || '';
    if (!titleVal.trim()) return;

    const descVal = (isDataObj ? dataOrEvent.description : newTaskDesc) || '';
    const prioVal = isDataObj ? dataOrEvent.priority : newTaskPriority;
    const dueVal = (isDataObj ? dataOrEvent.dueDate : newTaskDueDate) || null;
    const labelsVal = (isDataObj ? dataOrEvent.labels : newTaskLabels) || [];
    let targetProj = isDataObj ? dataOrEvent.projectId : newTaskProject;

    // Inside a project, always assign to the current project ID
    if (currentProject) {
      targetProj = currentProject.id;
    } else if (!targetProj && currentView && !['inbox', 'today', 'upcoming', 'completed'].includes(currentView)) {
      targetProj = currentView;
    }

    try {
      await createTaskGeneric({
        title: titleVal,
        description: descVal,
        priority: prioVal,
        projectId: targetProj,
        dueDate: dueVal,
        labels: labelsVal,
      });

      setNewTaskTitle('');
      setNewTaskDesc('');
      setNewTaskPriority(4);
      setNewTaskLabels([]);
      setNewTaskDueDate('');
    } catch {
      // Error is set in createTaskGeneric
    }
  };

  // Global Quick Add shortcut ('q')
  useEffect(() => {
    const handleGlobalKeyDown = (e) => {
      if ((e.key === 'q' || e.key === 'Q') && !e.ctrlKey && !e.metaKey && !e.altKey) {
        const tag = document.activeElement?.tagName?.toLowerCase();
        if (tag === 'input' || tag === 'textarea' || document.activeElement?.isContentEditable) {
          return;
        }
        if (!canEditWorkspace) return;
        e.preventDefault();
        setShowAddTaskModal(true);
      }
    };
    window.addEventListener('keydown', handleGlobalKeyDown);
    return () => window.removeEventListener('keydown', handleGlobalKeyDown);
  }, [canEditWorkspace]);

  // Delete Task(s)
  const handleDeleteTask = async (taskIdOrIds) => {
    if (!canEditWorkspace) return;
    const ids = Array.isArray(taskIdOrIds) ? taskIdOrIds : [taskIdOrIds];
    if (ids.length === 0) return;
    const idSet = new Set(ids);
    try {
      const toDelete = tasks.filter((t) => idSet.has(t.id));
      setTasks((prev) => prev.filter((t) => !idSet.has(t.id)));
      if (toDelete.length > 0) {
        setDeletedTasks((prev) => [
          ...toDelete.map((t) => ({ ...t, deleted: true })),
          ...prev.filter((t) => !idSet.has(t.id)),
        ]);
      }
      setSelectedTaskIds((prev) => {
        const next = new Set(prev);
        ids.forEach((id) => next.delete(id));
        return next;
      });
      if (editingTaskId && idSet.has(editingTaskId)) {
        handleCloseTaskDetail();
      }
      if (backendMode === 'bridge') {
        await Promise.all(
          ids.map((id) => fetch(`${bridgeUrl}/api/tasks/${id}`, { method: 'DELETE' }))
        );
      } else {
        await Promise.all(ids.map((id) => client.deleteTask(workspaceId, id)));
      }
    } catch (err) {
      setErrorMessage(err.message);
      loadData();
    }
  };

  // Restore Task from Trash
  const handleRestoreTask = async (taskId) => {
    if (!canEditWorkspace) return;
    try {
      const taskToRestore = deletedTasks.find((t) => t.id === taskId);
      setDeletedTasks((prev) => prev.filter((t) => t.id !== taskId));
      if (taskToRestore) {
        setTasks((prev) => [...prev, { ...taskToRestore, deleted: false }]);
      }
      if (backendMode === 'bridge') {
        loadData();
      } else {
        await client.restoreTask(workspaceId, taskId);
        loadData();
      }
    } catch (err) {
      setErrorMessage(err.message);
      loadData();
    }
  };

  // Duplicate Task(s)
  const handleDuplicateTask = async (taskOrTasks) => {
    if (!canEditWorkspace) return;
    const list = Array.isArray(taskOrTasks) ? taskOrTasks : [taskOrTasks];
    if (list.length === 0) return;
    try {
      const createdIds = [];
      await Promise.all(
        list.map(async (task) => {
          let created = null;
          if (backendMode === 'bridge') {
            const res = await fetch(`${bridgeUrl}/api/tasks`, {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({
                title: `${task.title} (copy)`,
                description: task.description || '',
                priority: task.priority || 4,
                projectId: task.projectId || null,
                dueDate: task.dueDate || null,
                deadline: task.deadline || null,
                labels: task.labels || [],
              }),
            });
            if (res.ok) created = await res.json();
          } else {
            created = await client.createTask(workspaceId, {
              title: `${task.title} (copy)`,
              description: task.description || '',
              priority: task.priority || 4,
              projectId: task.projectId || null,
              dueDate: task.dueDate || null,
              deadline: task.deadline || null,
              labels: task.labels || [],
            });
          }
          if (created && created.id) {
            createdIds.push(created.id);
          }
        })
      );
      if (createdIds.length > 0) {
        setCreatedTaskIds((prev) => new Set([...prev, ...createdIds]));
        setTimeout(() => {
          setCreatedTaskIds((prev) => {
            const next = new Set(prev);
            createdIds.forEach((id) => next.delete(id));
            return next;
          });
        }, 1200);
      }
      loadData();
    } catch (err) {
      setErrorMessage(err.message);
    }
  };

  // Update Task(s) (priority, due date, deadline, etc.)
  const handleUpdateTask = async (taskIdOrIds, updates) => {
    if (!canEditWorkspace) return;
    const ids = Array.isArray(taskIdOrIds) ? taskIdOrIds : [taskIdOrIds];
    if (ids.length === 0) return;
    const idSet = new Set(ids);
    setTasks((prev) =>
      prev.map((t) => {
        if (!idSet.has(t.id)) return t;
        const next = { ...t, ...updates };
        if (updates.deadline !== undefined) {
          next.deadline = updates.deadline || null;
        }
        if (updates.dueDate !== undefined) {
          next.dueDate = updates.dueDate || null;
          if (next.due) {
            next.due = updates.dueDate
              ? {
                  ...next.due,
                  date: updates.dueDate,
                  ...(updates.dueDatetime !== undefined
                    ? { datetime: updates.dueDatetime || null }
                    : {}),
                  ...(updates.dueTimezone !== undefined
                    ? { timezone: updates.dueTimezone || null }
                    : {}),
                }
              : null;
          } else if (updates.dueDate) {
            next.due = {
              date: updates.dueDate,
              datetime: updates.dueDatetime || null,
              timezone: updates.dueTimezone || null,
            };
          }
        } else if (updates.dueDatetime !== undefined || updates.dueTimezone !== undefined) {
          if (next.due) {
            next.due = {
              ...next.due,
              ...(updates.dueDatetime !== undefined
                ? { datetime: updates.dueDatetime || null }
                : {}),
              ...(updates.dueTimezone !== undefined
                ? { timezone: updates.dueTimezone || null }
                : {}),
            };
          }
        }
        if (updates.clearRecurrence) {
          next.recurrence = null;
        } else if (updates.recurrence !== undefined) {
          next.recurrence = updates.recurrence;
        }
        return next;
      })
    );
    try {
      if (backendMode === 'bridge') {
        await Promise.all(
          ids.map((id) =>
            fetch(`${bridgeUrl}/api/tasks/${id}`, {
              method: 'PATCH',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify(updates),
            })
          )
        );
      } else {
        const updatedList = await Promise.all(
          ids.map((id) => client.updateTask(workspaceId, id, updates))
        );
        const byId = new Map();
        updatedList.forEach((u) => {
          if (u && u.id) byId.set(u.id, u);
        });
        if (byId.size > 0) {
          setTasks((prev) =>
            prev.map((t) => {
              const updated = byId.get(t.id);
              if (!updated) return t;
              return {
                ...t,
                dueDate: updated.dueDate,
                due: updated.due || null,
                deadline:
                  updated.deadline !== undefined ? (updated.deadline?.date || null) : t.deadline,
                startDate: updated.startDate || t.startDate,
                updatedAt: updated.updatedAt || t.updatedAt,
              };
            })
          );
        }
      }
      loadData();
    } catch (err) {
      console.error('Failed to quick update task:', err);
      setErrorMessage(err.message);
      loadData();
    }
  };

  // Save Custom Recurrence
  const handleSaveCustomRecurrence = async (taskId, rule) => {
    if (!canEditWorkspace) return;
    const isRec = Boolean(rule);
    const targetTask = tasks.find((t) => t.id === taskId);
    if (!targetTask) return;

    const defaultDate = targetTask.dueDate || formatLocalDate();
    const shouldSetDueDate = isRec && !targetTask.dueDate;

    setTasks((prev) =>
      prev.map((t) =>
        t.id === taskId
          ? {
              ...t,
              recurrence: rule || null,
              dueDate: shouldSetDueDate ? defaultDate : t.dueDate,
              due: shouldSetDueDate
                ? { date: defaultDate, datetime: null, timezone: null }
                : t.due,
            }
          : t
      )
    );

    try {
      const payload = isRec
        ? {
            recurrence: rule,
            ...(shouldSetDueDate ? { dueDate: defaultDate } : {}),
          }
        : { clearRecurrence: true };

      if (backendMode === 'bridge') {
        await fetch(`${bridgeUrl}/api/tasks/${taskId}`, {
          method: 'PATCH',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(payload),
        });
      } else {
        const updated = await client.updateTask(workspaceId, taskId, payload);
        if (updated) {
          setTasks((prev) =>
            prev.map((t) =>
              t.id === taskId
                ? {
                    ...t,
                    dueDate: updated.dueDate,
                    due: updated.due || null,
                    recurrence: updated.recurrence !== undefined ? updated.recurrence : t.recurrence,
                  }
                : t
            )
          );
        }
      }
      loadData();
    } catch (err) {
      console.error('Failed to update task recurrence:', err);
      setErrorMessage(err.message);
      loadData();
    }
  };

  // Create Project
  const handleCreateProject = async (e) => {
    e.preventDefault();
    if (!canEditWorkspace) return;
    if (!newProjectName.trim()) return;
    try {
      let created;
      if (backendMode === 'bridge') {
        const res = await fetch(`${bridgeUrl}/api/projects`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            name: newProjectName.trim(),
            description: newProjectDesc.trim(),
            parentId: newProjectParent || null,
          }),
        });
        created = await res.json();
      } else {
        created = await client.createProject(workspaceId, {
          name: newProjectName.trim(),
          description: newProjectDesc.trim(),
          parentId: newProjectParent || null,
        });
      }
      if (created?.id && newProjectColor) {
        handleSetProjectColor(created.id, newProjectColor);
      }
      setNewProjectName('');
      setNewProjectDesc('');
      setNewProjectParent('');
      setNewProjectColor(PROJECT_COLORS[0]);
      setShowAddProjectModal(false);
      loadData();
    } catch (err) {
      setErrorMessage(err.message);
    }
  };

  const handleOpenEditProject = (project) => {
    if (!canEditWorkspace) return;
    setEditingProject(project);
    setEditProjectName(project.name || '');
    setEditProjectDesc(project.description || '');
    setEditProjectParent(project.effectiveParentId || project.parent?.id || '');
    setEditProjectColor(getProjectColor(project.id, projectColors));
  };

  const handleUpdateProject = async (e) => {
    e.preventDefault();
    if (!canEditWorkspace) return;
    if (!editingProject || !editProjectName.trim()) return;
    const projId = editingProject.id;
    try {
      const currentParent = editingProject.effectiveParentId || editingProject.parent?.id || null;
      const targetParent = editProjectParent || null;
      const parentChanged = currentParent !== targetParent;
      const updatePayload = {
        name: editProjectName.trim(),
        description: editProjectDesc.trim(),
      };
      if (parentChanged) {
        if (targetParent) {
          updatePayload.parentId = targetParent;
        } else {
          updatePayload.clearParent = true;
        }
      }

      if (backendMode === 'bridge') {
        await fetch(`${bridgeUrl}/api/projects/${projId}`, {
          method: 'PATCH',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(updatePayload),
        });
      } else {
        await client.updateProject(workspaceId, projId, updatePayload);
      }

      if (editProjectColor) {
        handleSetProjectColor(projId, editProjectColor);
      }

      setEditingProject(null);
      loadData();
    } catch (err) {
      setErrorMessage(err.message);
    }
  };

  const handleDeleteProject = async (projectId) => {
    if (!canEditWorkspace) return;
    const proj = projects.find((p) => p.id === projectId);
    const name = proj?.name || 'this project';
    if (!window.confirm(`Delete project "${name}"?`)) {
      return;
    }
    try {
      if (backendMode === 'bridge') {
        await fetch(`${bridgeUrl}/api/projects/${projectId}`, {
          method: 'DELETE',
        });
      } else {
        await client.deleteProject(workspaceId, projectId);
      }
      if (currentView === projectId) {
        handleNavigate('inbox');
      }
      loadData();
    } catch (err) {
      setErrorMessage(err.message);
    }
  };

  const handleMoveProject = async (projectId, targetParentId) => {
    if (!canEditWorkspace) return;
    try {
      if (backendMode === 'bridge') {
        await fetch(`${bridgeUrl}/api/projects/${projectId}`, {
          method: 'PATCH',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(
            targetParentId
              ? { parentId: targetParentId }
              : { clearParent: true }
          ),
        });
      } else {
        await client.updateProject(workspaceId, projectId, {
          parentId: targetParentId || undefined,
          clearParent: !targetParentId,
        });
      }
      loadData();
    } catch (err) {
      setErrorMessage(err.message);
    }
  };

  const validEditParentCandidates = useMemo(() => {
    if (!editingProject) return projects;
    const descendants = new Set();
    const queue = [editingProject.id];
    while (queue.length > 0) {
      const cur = queue.shift();
      for (const p of projects) {
        const parentId = p.effectiveParentId || p.parent?.id;
        if (parentId === cur && !descendants.has(p.id)) {
          descendants.add(p.id);
          queue.push(p.id);
        }
      }
    }
    return projects.filter((p) => p.id !== editingProject.id && !descendants.has(p.id));
  }, [editingProject, projects]);

  const handleSearchQueryChange = (nextQuery) => {
    setSearchQuery(nextQuery);
    if (nextQuery.trim() && currentView !== 'search') {
      handleNavigate('search');
    }
  };

  const activeSavedFilter = useMemo(() => {
    if (!currentView.startsWith('filter:')) return null;
    const fid = currentView.replace('filter:', '');
    return workspaceFilters.find((f) => f.id === fid) || null;
  }, [currentView, workspaceFilters]);

  const activeFilterQuery = useMemo(() => {
    if (searchQuery.trim()) return searchQuery.trim();
    if (activeSavedFilter?.query) return activeSavedFilter.query.trim();
    return BUILT_IN_VIEW_FILTERS[currentView] || '';
  }, [searchQuery, activeSavedFilter, currentView]);

  useEffect(() => {
    if (!activeFilterQuery) {
      setServerFilteredTasks(null);
      setFilterError('');
      return;
    }
    let cancelled = false;
    const timer = setTimeout(async () => {
      try {
        if (backendMode === 'bridge') {
          const res = await fetch(
            `${bridgeUrl}/api/tasks?filter=${encodeURIComponent(activeFilterQuery)}`
          );
          const payload = await res.json();
          if (!res.ok) throw new Error(payload?.error || `HTTP ${res.status}`);
          if (!cancelled) {
            setServerFilteredTasks(Array.isArray(payload) ? payload : []);
            setFilterError('');
          }
        } else {
          if (!workspaceId) return;
          const nodes = await client.fetchFilteredTasks(
            workspaceId,
            activeFilterQuery,
            effectiveTzOffset
          );
          if (cancelled) return;
          const mapped = (nodes || [])
            .filter((t) => !t.deleted)
            .map(mapTaskNode);
          setServerFilteredTasks(mapped);
          setFilterError('');
        }
      } catch (err) {
        if (!cancelled) {
          setFilterError(err?.message || 'Invalid filter expression');
        }
      }
    }, 150);

    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [activeFilterQuery, effectiveTzOffset, backendMode, bridgeUrl, client, workspaceId, tasks]);

  const handleSaveFilter = async ({ id, name, query, color }) => {
    setFilterModalError('');
    try {
      if (backendMode === 'bridge') {
        const url = id ? `${bridgeUrl}/api/filters/${id}` : `${bridgeUrl}/api/filters`;
        const res = await fetch(url, {
          method: id ? 'PATCH' : 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ name, query, color }),
        });
        const payload = await res.json();
        if (!res.ok) throw new Error(payload?.error || `HTTP ${res.status}`);
        setWorkspaceFilters((prev) =>
          id ? prev.map((f) => (f.id === id ? payload : f)) : [...prev, payload]
        );
        setShowFilterModal(false);
        setEditingFilter(null);
        handleNavigate(`filter:${payload.id}`);
      } else {
        const saved = id
          ? await client.updateFilter(workspaceId, id, { name, query, color })
          : await client.createFilter(workspaceId, { name, query, color });
        setWorkspaceFilters((prev) =>
          id ? prev.map((f) => (f.id === id ? saved : f)) : [...prev, saved]
        );
        setShowFilterModal(false);
        setEditingFilter(null);
        handleNavigate(`filter:${saved.id}`);
      }
    } catch (err) {
      setFilterModalError(err?.message || 'Failed to save filter');
    }
  };

  const handleDeleteFilter = async (flt) => {
    try {
      if (backendMode === 'bridge') {
        const res = await fetch(`${bridgeUrl}/api/filters/${flt.id}`, { method: 'DELETE' });
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
      } else {
        await client.deleteFilter(workspaceId, flt.id);
      }
      setWorkspaceFilters((prev) => prev.filter((f) => f.id !== flt.id));
      if (currentView === `filter:${flt.id}`) {
        handleNavigate('inbox');
      }
    } catch (err) {
      setErrorMessage(err?.message || 'Failed to delete filter');
    }
  };

  const handleChangeFilterColor = async (flt, color) => {
    try {
      if (backendMode === 'bridge') {
        const res = await fetch(`${bridgeUrl}/api/filters/${flt.id}`, {
          method: 'PATCH',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ color }),
        });
        const payload = await res.json();
        if (!res.ok) throw new Error(payload?.error || `HTTP ${res.status}`);
        setWorkspaceFilters((prev) => prev.map((f) => (f.id === flt.id ? payload : f)));
      } else {
        const updated = await client.updateFilter(workspaceId, flt.id, { color });
        setWorkspaceFilters((prev) => prev.map((f) => (f.id === flt.id ? updated : f)));
      }
    } catch (err) {
      setErrorMessage(err?.message || 'Failed to update filter color');
    }
  };

  // Refresh saved filter & built-in view task counts when tasks change
  useEffect(() => {
    if (skipNextCountRefreshRef.current) {
      skipNextCountRefreshRef.current = false;
      return;
    }
    const viewEntries = Object.entries(BUILT_IN_VIEW_FILTERS);
    const viewQueries = viewEntries.map(([, q]) => q);
    let cancelled = false;
    const timer = setTimeout(async () => {
      try {
        if (backendMode === 'bridge') {
          const [filtersRes, countsRes] = await Promise.all([
            fetch(`${bridgeUrl}/api/filters`),
            fetch(`${bridgeUrl}/api/filter-counts`, {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ queries: viewQueries }),
            }),
          ]);
          if (cancelled) return;
          if (filtersRes.ok) {
            const payload = await filtersRes.json();
            if (Array.isArray(payload)) setWorkspaceFilters(payload);
          }
          if (countsRes.ok) {
            const { counts } = await countsRes.json();
            if (Array.isArray(counts)) {
              const next = {};
              viewEntries.forEach(([key], idx) => {
                next[key] = counts[idx] ?? 0;
              });
              setViewCounts(next);
            }
          }
        } else if (workspaceId) {
          const { filters: fCounts, queryCounts } = await client.fetchFilterCounts(
            workspaceId,
            viewQueries,
            effectiveTzOffset
          );
          if (cancelled) return;
          if (Array.isArray(fCounts)) {
            const countMap = new Map(fCounts.map((c) => [c.id, c.taskCount]));
            setWorkspaceFilters((prev) =>
              prev.map((f) =>
                countMap.has(f.id) ? { ...f, taskCount: countMap.get(f.id) } : f
              )
            );
          }
          if (Array.isArray(queryCounts)) {
            const next = {};
            viewEntries.forEach(([key], idx) => {
              next[key] = queryCounts[idx] ?? 0;
            });
            setViewCounts(next);
          }
        }
      } catch {
        // Non-fatal background count refresh
      }
    }, 250);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [tasks, effectiveTzOffset, backendMode, bridgeUrl, client, workspaceId]);

  // Filter active tasks for the main list
  const filteredTasks = useMemo(() => {
    if (currentView === 'search' && !searchQuery.trim()) {
      return [];
    }
    if (activeFilterQuery) {
      const source = serverFilteredTasks || [];
      const includeCompletedInFilter =
        (currentView === 'search' || currentView.startsWith('filter:')) &&
        queryMentionsCompleted(activeFilterQuery);
      return source.filter(
        (t) =>
          !t.deleted &&
          (includeCompletedInFilter || !t.isCompleted || completingTaskIds.has(t.id))
      );
    }

    return tasks.filter((t) => {
      if (t.deleted) return false;

      // If viewing the dedicated Completed tab, show all completed tasks
      if (currentView === 'completed') {
        return t.isCompleted;
      }
      if (currentView === 'trash') {
        return false;
      }

      // In all other views, the main task list only shows uncompleted tasks (unless animating completion)
      if (t.isCompleted && !completingTaskIds.has(t.id)) return false;

      // View filters
      if (currentView === 'inbox') {
        return !t.projectId;
      } else if (currentView === 'today') {
        return true;
      } else if (currentView === 'upcoming') {
        return true;
      } else if (currentView.startsWith('label:')) {
        const targetLabel = currentView.replace('label:', '');
        return (
          t.labels &&
          t.labels.some((l) => l.toLowerCase() === targetLabel.toLowerCase())
        );
      } else {
        // Specific project ID
        return t.projectId === currentView;
      }
    });
  }, [tasks, currentView, activeFilterQuery, serverFilteredTasks, completingTaskIds]);

  // Completed tasks matching the current view (to render below "Add Task")
  const completedTasksInView = useMemo(() => {
    if (currentView === 'completed' || currentView === 'trash') {
      return [];
    }
    if (currentView === 'search' && !searchQuery.trim()) {
      return [];
    }

    if (activeFilterQuery) {
      const source = serverFilteredTasks || [];
      return source.filter((t) => !t.deleted && t.isCompleted);
    }

    return tasks.filter((t) => {
      if (t.deleted) return false;
      if (!t.isCompleted) return false;

      // View filters
      if (currentView === 'inbox') {
        return !t.projectId;
      } else if (currentView === 'today') {
        return true;
      } else if (currentView === 'upcoming') {
        return true;
      } else if (currentView.startsWith('label:')) {
        const targetLabel = currentView.replace('label:', '');
        return (
          t.labels &&
          t.labels.some((l) => l.toLowerCase() === targetLabel.toLowerCase())
        );
      } else {
        // Specific project ID
        return t.projectId === currentView;
      }
    });
  }, [tasks, currentView, activeFilterQuery, serverFilteredTasks, completingTaskIds]);

  // Distinct labels across workspace definitions and all tasks
  const allLabels = useMemo(() => {
    const map = new Map();
    (workspaceLabels || []).forEach((l) => {
      if (l && l.name) {
        map.set(l.name.toLowerCase(), { name: l.name, color: l.color || null });
      }
    });
    tasks.forEach((t) => {
      (t.labels || []).forEach((l) => {
        if (l && !map.has(l.toLowerCase())) {
          map.set(l.toLowerCase(), { name: l, color: null });
        }
      });
    });
    return Array.from(map.values()).sort((a, b) => a.name.localeCompare(b.name));
  }, [workspaceLabels, tasks]);

  const labelColorMap = useMemo(() => {
    const m = {};
    allLabels.forEach((l) => {
      if (l.color) m[l.name.toLowerCase()] = l.color;
    });
    return m;
  }, [allLabels]);

  const handleToggleTaskLabel = async (taskIdOrIds, labelName, willAdd) => {
    if (!canEditWorkspace) return;
    const ids = Array.isArray(taskIdOrIds) ? taskIdOrIds : [taskIdOrIds];
    if (ids.length === 0) return;
    const idSet = new Set(ids);
    const targetTasks = tasks.filter((t) => idSet.has(t.id));
    const shouldAdd =
      willAdd !== undefined
        ? willAdd
        : !targetTasks.every((t) => (t.labels || []).includes(labelName));
    setTasks((prev) =>
      prev.map((t) => {
        if (!idSet.has(t.id)) return t;
        const current = t.labels || [];
        const updated = shouldAdd
          ? current.includes(labelName)
            ? current
            : [...current, labelName]
          : current.filter((x) => x !== labelName);
        return { ...t, labels: updated };
      })
    );
    try {
      if (backendMode === 'bridge') {
        await Promise.all(
          ids.map((id) =>
            fetch(`${bridgeUrl}/api/tasks/${id}`, {
              method: 'PATCH',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify(
                shouldAdd ? { addLabels: [labelName] } : { removeLabels: [labelName] }
              ),
            })
          )
        );
      } else {
        await Promise.all(
          ids.map((id) =>
            client.updateTask(workspaceId, id, {
              [shouldAdd ? 'addLabels' : 'removeLabels']: [labelName],
            })
          )
        );
      }
    } catch (err) {
      console.error('Failed to toggle task label:', err);
      setErrorMessage(err.message);
    }
  };

  const handleCreateWorkspaceLabel = async (rawName, color, autoAssignTaskId = null) => {
    if (!canEditWorkspace) return null;
    const name = rawName.trim().replace(/^@/, '');
    if (!name) return null;
    const existing = allLabels.find((l) => l.name.toLowerCase() === name.toLowerCase());
    const labelName = existing ? existing.name : name;

    if (!existing) {
      setWorkspaceLabels((prev) => [...prev, { name: labelName, color: color || null }]);
      try {
        if (backendMode !== 'bridge') {
          await client.createLabel(workspaceId, labelName, color || null);
        }
      } catch (err) {
        console.error('Failed to create workspace label:', err);
      }
    }

    if (autoAssignTaskId) {
      await handleToggleTaskLabel(autoAssignTaskId, labelName, true);
    }
    return labelName;
  };

  const handleChangeLabelColor = async (lbl, color) => {
    setWorkspaceLabels((prev) => {
      const exists = prev.some((l) => l.name.toLowerCase() === lbl.name.toLowerCase());
      if (exists) {
        return prev.map((l) =>
          l.name.toLowerCase() === lbl.name.toLowerCase() ? { ...l, color } : l
        );
      }
      return [...prev, { name: lbl.name, color }];
    });
    try {
      if (backendMode !== 'bridge') {
        await client.createLabel(workspaceId, lbl.name, color);
      }
    } catch (err) {
      setErrorMessage(err?.message || 'Failed to update label color');
    }
  };

  const handleDeleteLabel = async (lbl) => {
    setWorkspaceLabels((prev) =>
      prev.filter((l) => l.name.toLowerCase() !== lbl.name.toLowerCase())
    );
    try {
      if (backendMode !== 'bridge') {
        await client.deleteLabel(workspaceId, lbl.name);
      }
      if (currentView === `label:${lbl.name}`) {
        handleNavigate('inbox');
      }
    } catch (err) {
      setErrorMessage(err?.message || 'Failed to delete label');
    }
  };

  const currentProject = useMemo(() => {
    return projects.find((p) => p.id === currentView);
  }, [projects, currentView]);

  useEffect(() => {
    setIsLabelSelectorOpen(false);
  }, [editingTaskId]);

  const activeTaskFromList = editingTaskId
    ? tasks.find((t) => t.id === editingTaskId)
    : null;

  if (activeTaskFromList) {
    activeTaskRef.current = activeTaskFromList;
  } else if (!editingTaskId && !closingTask) {
    activeTaskRef.current = null;
  }

  const isClosingTask = Boolean(closingTask);
  const editingTask = editingTaskId
    ? (activeTaskFromList || activeTaskRef.current)
    : closingTask;

  // Helper to compare projects by sortKey (ASCII byte order) with fallback to name and id
  const compareProjects = (a, b) => {
    const sa = a.sortKey || '';
    const sb = b.sortKey || '';
    if (sa && sb && sa !== sb) {
      return sa < sb ? -1 : 1;
    }
    if (sa && !sb) return -1;
    if (!sa && sb) return 1;
    const nameCmp = (a.name || '').localeCompare(b.name || '');
    if (nameCmp !== 0) return nameCmp;
    return (a.id || '').localeCompare(b.id || '');
  };

  // Helper to detect if candidateChildId is already a descendant of ancestorId (prevents cycles)
  const isDescendantOf = (candidateChildId, ancestorId, allProjects) => {
    let cur = allProjects.find((p) => p.id === candidateChildId);
    const visited = new Set();
    while (cur) {
      const parentId = cur.effectiveParentId || cur.parent?.id;
      if (!parentId || visited.has(parentId)) break;
      if (parentId === ancestorId) return true;
      visited.add(parentId);
      cur = allProjects.find((p) => p.id === parentId);
    }
    return false;
  };

  // Recursive render of a project node in the collapsible tree
  const renderProjectNode = (proj, depth = 0) => {
    const hasChildren = proj.children && proj.children.length > 0;
    const isCollapsed = Boolean(collapsedProjects[proj.id]);
    const count = tasks.filter((t) => t.projectId === proj.id && !t.isCompleted).length;
    const isSelected = currentView === proj.id;
    const isDragging = draggedItem?.type === 'project' && draggedItem?.id === proj.id;
    const isProjectDropTarget = dragOverTarget?.type === 'project-target' && dragOverTarget?.id === proj.id;
    const isDragOver = dragOverTarget?.type === 'project' && dragOverTarget?.id === proj.id;

    return (
      <React.Fragment key={proj.id}>
        <SidebarNavItem
          icon={<AtIcon size={15} color={getProjectColor(proj.id)} />}
          label={proj.name}
          count={count}
          showZeroCount={true}
          isActive={isSelected}
          depth={depth}
          hasChildren={hasChildren}
          isCollapsed={isCollapsed}
          onToggleCollapse={(e) => toggleProjectCollapse(proj.id, e)}
          collapseTitle={isCollapsed ? 'Expand project' : 'Collapse project'}
          labelStyle={{ fontWeight: isSelected ? 600 : 500 }}
          badge={
            proj.hasCycleConflict ? (
              <span
                className="cycle-conflict-tag"
                title="Cycle detected! Root resolved automatically by CRDT."
              >
                <WarningIcon size={10} />
                cycle
              </span>
            ) : null
          }
          className={`${isDragging ? 'is-dragging' : ''} ${
            isProjectDropTarget ? 'drop-target-project' : ''
          } ${isDragOver && dragOverTarget.position === 'top' ? 'drop-indicator-top' : ''} ${
            isDragOver && dragOverTarget.position === 'bottom' ? 'drop-indicator-bottom' : ''
          } ${isDragOver && dragOverTarget.position === 'inside' ? 'drop-target-inside' : ''}`}
          data-drag-project-id={proj.id}
          onClick={() => {
            if (touchJustDraggedRef.current) return;
            handleNavigate(proj.id);
          }}
          onContextMenu={(e) => {
            if (!canEditWorkspace) return;
            e.preventDefault();
            e.stopPropagation();
            setProjectContextMenu({
              project: proj,
              x: e.clientX,
              y: e.clientY,
            });
          }}
          onTouchStart={(e) => {
            if (!canEditWorkspace) return;
            handleTouchStart(e, {
              type: 'project',
              id: proj.id,
              name: proj.name,
              sortKey: proj.sortKey,
            });
          }}
          onTouchEnd={handleTouchEndClean}
          onTouchCancel={handleTouchEndClean}
          draggable={canEditWorkspace}
          onDragStart={(e) => {
            e.stopPropagation();
            e.dataTransfer.setData('text/plain', JSON.stringify({ type: 'project', id: proj.id }));
            e.dataTransfer.effectAllowed = 'copyMove';
            setDraggedItem({ type: 'project', id: proj.id, name: proj.name });
          }}
          onDragOver={(e) => {
            e.preventDefault();
            e.stopPropagation();
            if (draggedItem?.type === 'task') {
              // Hovering task over project nav item: target for move
              setDragOverTarget({ type: 'project-target', id: proj.id });
              e.dataTransfer.dropEffect = 'move';
            } else if (draggedItem?.type === 'project' && draggedItem.id !== proj.id) {
              // Cannot drop into self or descendants (cycle prevention)
              if (isDescendantOf(proj.id, draggedItem.id, projects)) {
                e.dataTransfer.dropEffect = 'none';
                return;
              }
              const rect = e.currentTarget.getBoundingClientRect();
              const relY = e.clientY - rect.top;
              const relX = e.clientX - rect.left;
              let pos = 'inside';
              if (depth > 0) {
                // In a nested list: 50/50 split for top/bottom sibling reordering.
                // Nesting deeper only triggers if dragging far to the right in the middle.
                if (relX > 160 && relY >= rect.height * 0.35 && relY <= rect.height * 0.65) {
                  pos = 'inside';
                } else {
                  pos = relY < rect.height * 0.5 ? 'top' : 'bottom';
                }
              } else {
                if (relY < rect.height * 0.35) {
                  pos = 'top';
                } else if (relY > rect.height * 0.65 && (!hasChildren || isCollapsed)) {
                  pos = 'bottom';
                } else {
                  pos = 'inside';
                }
              }
              setDragOverTarget({ type: 'project', id: proj.id, position: pos });
              e.dataTransfer.dropEffect = 'move';
            }
          }}
          onDragLeave={(e) => {
            e.stopPropagation();
            if (e.currentTarget.contains(e.relatedTarget)) return;
            if (dragOverTarget?.id === proj.id) {
              setDragOverTarget(null);
            }
          }}
          onDrop={(e) => {
            e.preventDefault();
            e.stopPropagation();
            if (draggedItem?.type === 'task') {
              // Task(s) dropped onto project nav item -> Move task(s) to project!
              handleMoveTaskToProject(
                draggedItem.ids?.length ? draggedItem.ids : draggedItem.id,
                proj.id
              );
            } else if (draggedItem?.type === 'project' && draggedItem.id !== proj.id) {
              // Project dropped onto project -> Reorder or nest project!
              const rect = e.currentTarget.getBoundingClientRect();
              const relY = e.clientY - rect.top;
              const relX = e.clientX - rect.left;
              let pos = 'inside';
              if (depth > 0) {
                if (relX > 160 && relY >= rect.height * 0.35 && relY <= rect.height * 0.65) {
                  pos = 'inside';
                } else {
                  pos = relY < rect.height * 0.5 ? 'top' : 'bottom';
                }
              } else {
                if (relY < rect.height * 0.35) {
                  pos = 'top';
                } else if (relY > rect.height * 0.65 && (!hasChildren || isCollapsed)) {
                  pos = 'bottom';
                } else {
                  pos = 'inside';
                }
              }
              handleReorderProject(draggedItem.id, proj.id, pos);
            }
            setDraggedItem(null);
            setDragOverTarget(null);
          }}
          onDragEnd={() => {
            setDraggedItem(null);
            setDragOverTarget(null);
          }}
        />

        {hasChildren && !isCollapsed && (
          <div className="project-subtree">
            {proj.children.map((child) => renderProjectNode(child, depth + 1))}
            {draggedItem?.type === 'project' && !isDescendantOf(proj.id, draggedItem.id, projects) && (
              <div
                className={`project-subtree-drop-slot ${
                  dragOverTarget?.type === 'project-subtree-end' && dragOverTarget?.parentId === proj.id
                    ? 'active'
                    : ''
                }`}
                data-drag-subtree-end={proj.id}
                onDragOver={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  setDragOverTarget({ type: 'project-subtree-end', parentId: proj.id });
                  e.dataTransfer.dropEffect = 'move';
                }}
                onDragLeave={(e) => {
                  e.stopPropagation();
                  if (dragOverTarget?.type === 'project-subtree-end' && dragOverTarget?.parentId === proj.id) {
                    setDragOverTarget(null);
                  }
                }}
                onDrop={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  const children = projects
                    .filter((p) => {
                      const pId = p.effectiveParentId || p.parent?.id;
                      return pId === proj.id && p.id !== draggedItem.id;
                    })
                    .sort(compareProjects);
                  const lastChild = children[children.length - 1];
                  if (lastChild) {
                    handleReorderProject(draggedItem.id, lastChild.id, 'bottom');
                  } else {
                    handleReorderProject(draggedItem.id, proj.id, 'inside');
                  }
                  setDraggedItem(null);
                  setDragOverTarget(null);
                }}
              />
            )}
          </div>
        )}
      </React.Fragment>
    );
  };

  // Build hierarchical project tree: nodes with children based on effectiveParentId / parent.id
  const projectTree = useMemo(() => {
    const nodeMap = new Map();
    projects.forEach((p) => {
      nodeMap.set(p.id, {
        ...p,
        effectiveParentId: p.effectiveParentId || p.parent?.id || null,
        children: [],
      });
    });

    const roots = [];
    nodeMap.forEach((node) => {
      if (node.effectiveParentId && nodeMap.has(node.effectiveParentId)) {
        nodeMap.get(node.effectiveParentId).children.push(node);
      } else {
        roots.push(node);
      }
    });

    // Sort by sortKey or name using ASCII order
    const sortNodes = (nodes) => {
      nodes.sort(compareProjects);
      nodes.forEach((n) => sortNodes(n.children));
    };
    sortNodes(roots);
    return roots;
  }, [projects]);

  // Project hierarchy breadcrumbs for the active project
  const projectBreadcrumbs = useMemo(() => {
    if (!currentProject) return [];
    const trail = [currentProject];
    const projectMap = new Map(projects.map((p) => [p.id, p]));
    let curr = currentProject;
    const visited = new Set([curr.id]);

    while (curr) {
      const parentId = curr.effectiveParentId || curr.parent?.id;
      if (parentId && projectMap.has(parentId) && !visited.has(parentId)) {
        visited.add(parentId);
        curr = projectMap.get(parentId);
        trail.unshift(curr);
      } else {
        break;
      }
    }
    return trail;
  }, [currentProject, projects]);

  const handleSelectWorkspace = (newWsId) => {
    setIsWorkspaceMenuOpen(false);
    setIsSidebarWorkspaceOpen(false);
    if (newWsId === workspaceId) {
      return;
    }
    setWorkspaceId(newWsId);
    localStorage.setItem('nyd_ws', newWsId);
    handleNavigate('inbox');
  };

  const handleCreateWorkspace = async (e) => {
    e.preventDefault();
    if (!newWorkspaceName.trim()) return;
    try {
      const created = await client.createWorkspace(newWorkspaceName.trim());
      if (created && created.id) {
        setWorkspacesList((prev) => [...prev, created]);
        setWorkspaceId(created.id);
        localStorage.setItem('nyd_ws', created.id);
        handleNavigate('inbox');
      }
      setNewWorkspaceName('');
      setShowNewWorkspaceModal(false);
      loadData();
    } catch (err) {
      setErrorMessage(err.message);
    }
  };

  const sortTasksList = (list, sortField, direction) => {
    const factor = direction === 'desc' ? -1 : 1;
    return [...list].sort((a, b) => {
      if (sortField === 'priority') {
        const pa = a.priority || 4;
        const pb = b.priority || 4;
        if (pa !== pb) return (pa - pb) * factor;
      } else if (sortField === 'dueDate') {
        if (!a.dueDate && !b.dueDate) return 0;
        if (!a.dueDate) return 1;
        if (!b.dueDate) return -1;
        const cmp = a.dueDate.localeCompare(b.dueDate);
        if (cmp !== 0) return cmp * factor;
      } else if (sortField === 'deadline') {
        if (!a.deadline && !b.deadline) return 0;
        if (!a.deadline) return 1;
        if (!b.deadline) return -1;
        const cmp = a.deadline.localeCompare(b.deadline);
        if (cmp !== 0) return cmp * factor;
      } else if (sortField === 'title') {
        const cmp = (a.title || '').localeCompare(b.title || '');
        if (cmp !== 0) return cmp * factor;
      } else if (sortField === 'createdAt') {
        const ta = new Date(a.createdAt || 0).getTime();
        const tb = new Date(b.createdAt || 0).getTime();
        if (ta !== tb) return (ta - tb) * factor;
      }
      // Default: sortKey manual order
      const sa = a.sortKey || '';
      const sb = b.sortKey || '';
      const cmp = sa < sb ? -1 : sa > sb ? 1 : 0;
      return cmp * (sortField === 'default' && direction === 'desc' ? -1 : 1);
    });
  };

  const taskGroups = useMemo(() => {
    if (groupBy === 'none') {
      return [
        {
          key: 'all',
          title: null,
          tasks: sortTasksList(filteredTasks, sortBy, sortDirection),
        },
      ];
    }

    if (groupBy === 'priority') {
      const pMap = { 1: [], 2: [], 3: [], 4: [] };
      filteredTasks.forEach((t) => {
        const p = t.priority && pMap[t.priority] ? t.priority : 4;
        pMap[p].push(t);
      });
      return [1, 2, 3, 4]
        .filter((p) => pMap[p].length > 0 || p === 1 || p === 4)
        .map((p) => ({
          key: `priority-${p}`,
          title: PRIORITY_META[p]?.label || `Priority ${p}`,
          color: PRIORITY_META[p]?.color,
          icon: <PriorityFlagIcon priority={p} size={15} />,
          count: pMap[p].length,
          tasks: sortTasksList(pMap[p], sortBy, sortDirection),
        }));
    }

    if (groupBy === 'status') {
      const statusOrder = ['Todo', 'InProgress', 'Done'];
      const sMap = { Todo: [], InProgress: [], Done: [] };
      filteredTasks.forEach((t) => {
        let s = t.status || (t.isCompleted ? 'Done' : 'Todo');
        if (s === 'Canceled') s = 'Todo';
        if (sMap[s]) sMap[s].push(t);
        else sMap.Todo.push(t);
      });
      const statusLabels = {
        Todo: 'To Do',
        InProgress: 'In Progress',
        Done: 'Done',
      };
      return statusOrder
        .filter((s) => sMap[s].length > 0 || s === 'Todo' || s === 'InProgress')
        .map((s) => ({
          key: `status-${s}`,
          title: statusLabels[s] || s,
          color: s === 'Done' ? '#058527' : s === 'InProgress' ? '#246fe0' : '#808080',
          count: sMap[s].length,
          tasks: sortTasksList(sMap[s], sortBy, sortDirection),
        }));
    }

    if (groupBy === 'project') {
      const projMap = new Map();
      projMap.set('inbox', {
        key: 'proj-inbox',
        title: 'Inbox',
        icon: <InboxIcon size={15} />,
        tasks: [],
      });
      projects.forEach((p) => {
        projMap.set(p.id, {
          key: `proj-${p.id}`,
          title: p.name,
          color: getProjectColor(p.id),
          icon: <AtIcon size={15} color={getProjectColor(p.id)} />,
          tasks: [],
        });
      });
      filteredTasks.forEach((t) => {
        if (t.projectId && projMap.has(t.projectId)) {
          projMap.get(t.projectId).tasks.push(t);
        } else {
          projMap.get('inbox').tasks.push(t);
        }
      });
      return Array.from(projMap.values())
        .filter((g) => g.tasks.length > 0)
        .map((g) => ({
          ...g,
          count: g.tasks.length,
          tasks: sortTasksList(g.tasks, sortBy, sortDirection),
        }));
    }

    if (groupBy === 'dueDate') {
      const todayStr = formatLocalDate();
      const groups = {
        overdue: { key: 'overdue', title: 'Overdue', color: '#d1453b', tasks: [] },
        today: { key: 'today', title: 'Today', color: '#058527', tasks: [] },
        tomorrow: { key: 'tomorrow', title: 'Tomorrow', color: '#eb8909', tasks: [] },
        upcoming: { key: 'upcoming', title: 'Later', color: '#246fe0', tasks: [] },
        noDate: { key: 'noDate', title: 'No Due Date', color: '#808080', tasks: [] },
      };

      const tomorrow = new Date();
      tomorrow.setDate(tomorrow.getDate() + 1);
      const tomorrowStr = formatLocalDate(tomorrow);

      filteredTasks.forEach((t) => {
        if (!t.dueDate) {
          groups.noDate.tasks.push(t);
        } else if (t.dueDate < todayStr) {
          groups.overdue.tasks.push(t);
        } else if (t.dueDate === todayStr) {
          groups.today.tasks.push(t);
        } else if (t.dueDate === tomorrowStr) {
          groups.tomorrow.tasks.push(t);
        } else {
          groups.upcoming.tasks.push(t);
        }
      });

      return Object.values(groups)
        .filter((g) => g.tasks.length > 0)
        .map((g) => ({
          ...g,
          count: g.tasks.length,
          tasks: sortTasksList(g.tasks, sortBy, sortDirection),
        }));
    }

    if (groupBy === 'deadline') {
      const todayStr = formatLocalDate();
      const tomorrow = new Date();
      tomorrow.setDate(tomorrow.getDate() + 1);
      const tomorrowStr = formatLocalDate(tomorrow);

      const nextWeek = new Date();
      nextWeek.setDate(nextWeek.getDate() + 7);
      const nextWeekStr = formatLocalDate(nextWeek);

      const groups = {
        overdue: { key: 'dl-overdue', title: 'Overdue Deadline', color: '#d1453b', icon: <DeadlineIcon size={15} color="#d1453b" />, tasks: [] },
        today: { key: 'dl-today', title: 'Due Today', color: '#d1453b', icon: <DeadlineIcon size={15} color="#d1453b" />, tasks: [] },
        tomorrow: { key: 'dl-tomorrow', title: 'Due Tomorrow', color: '#eb8909', icon: <DeadlineIcon size={15} color="#eb8909" />, tasks: [] },
        nextWeek: { key: 'dl-nextWeek', title: 'Next 7 Days', color: '#246fe0', icon: <DeadlineIcon size={15} color="#246fe0" />, tasks: [] },
        later: { key: 'dl-later', title: 'Later', color: '#692fc2', icon: <DeadlineIcon size={15} color="#692fc2" />, tasks: [] },
        noDeadline: { key: 'dl-none', title: 'No Deadline', color: '#808080', icon: <DeadlineIcon size={15} color="#808080" />, tasks: [] },
      };

      filteredTasks.forEach((t) => {
        if (!t.deadline) {
          groups.noDeadline.tasks.push(t);
        } else if (t.deadline < todayStr) {
          groups.overdue.tasks.push(t);
        } else if (t.deadline === todayStr) {
          groups.today.tasks.push(t);
        } else if (t.deadline === tomorrowStr) {
          groups.tomorrow.tasks.push(t);
        } else if (t.deadline <= nextWeekStr) {
          groups.nextWeek.tasks.push(t);
        } else {
          groups.later.tasks.push(t);
        }
      });

      return Object.values(groups)
        .filter((g) => g.tasks.length > 0)
        .map((g) => ({
          ...g,
          count: g.tasks.length,
          tasks: sortTasksList(g.tasks, sortBy, sortDirection),
        }));
    }

    if (groupBy === 'createdAt') {
      const now = new Date();
      const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
      const startOfYesterday = startOfToday - 86400000;
      const startOfWeek = startOfToday - 6 * 86400000;
      const startOfMonth = startOfToday - 29 * 86400000;

      const groups = {
        today: { key: 'cr-today', title: 'Created Today', color: '#058527', tasks: [] },
        yesterday: { key: 'cr-yesterday', title: 'Created Yesterday', color: '#eb8909', tasks: [] },
        thisWeek: { key: 'cr-week', title: 'Earlier this week', color: '#246fe0', tasks: [] },
        thisMonth: { key: 'cr-month', title: 'Earlier this month', color: '#808080', tasks: [] },
        older: { key: 'cr-older', title: 'Older', color: '#999999', tasks: [] },
        noDate: { key: 'cr-none', title: 'No Creation Date', color: '#b0b0b0', tasks: [] },
      };

      filteredTasks.forEach((t) => {
        if (!t.createdAt) {
          groups.noDate.tasks.push(t);
          return;
        }
        const createdTime = new Date(t.createdAt).getTime();
        if (isNaN(createdTime)) {
          groups.noDate.tasks.push(t);
        } else if (createdTime >= startOfToday) {
          groups.today.tasks.push(t);
        } else if (createdTime >= startOfYesterday) {
          groups.yesterday.tasks.push(t);
        } else if (createdTime >= startOfWeek) {
          groups.thisWeek.tasks.push(t);
        } else if (createdTime >= startOfMonth) {
          groups.thisMonth.tasks.push(t);
        } else {
          groups.older.tasks.push(t);
        }
      });

      return Object.values(groups)
        .filter((g) => g.tasks.length > 0)
        .map((g) => ({
          ...g,
          count: g.tasks.length,
          tasks: sortTasksList(g.tasks, sortBy, sortDirection),
        }));
    }

    return [
      {
        key: 'all',
        title: null,
        tasks: sortTasksList(filteredTasks, sortBy, sortDirection),
      },
    ];
  }, [filteredTasks, groupBy, sortBy, sortDirection, projects]);

  const visibleOrderedTaskIds = useMemo(() => {
    const ids = [];
    taskGroups.forEach((g) => {
      if (!collapsedGroups[g.key]) {
        g.tasks.forEach((t) => ids.push(t.id));
      }
    });
    return ids;
  }, [taskGroups, collapsedGroups]);

  useEffect(() => {
    setIsEditingDesc(false);
  }, [editingTaskId]);

  useEffect(() => {
    const onKeyDown = (e) => {
      if (e.key === 'Escape' && selectedTaskIds.size > 0 && !contextMenu) {
        setSelectedTaskIds(new Set());
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [selectedTaskIds.size, contextMenu]);

  const handleSaveDescription = async (taskId, desc) => {
    if (!canEditWorkspace) return;
    try {
      if (backendMode === 'bridge') {
        await fetch(`${bridgeUrl}/api/tasks/${taskId}`, {
          method: 'PATCH',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ description: desc }),
        });
      } else {
        await client.updateTask(workspaceId, taskId, {
          description: desc,
        });
      }
    } catch (err) {
      setErrorMessage(err.message);
      loadData();
    }
  };

  const handleMoveTaskToProject = async (taskIdOrIds, targetProjId) => {
    if (!canEditWorkspace) return;
    const ids = Array.isArray(taskIdOrIds) ? taskIdOrIds : [taskIdOrIds];
    if (ids.length === 0) return;
    const idSet = new Set(ids);
    const isInbox = !targetProjId || targetProjId === 'inbox';
    const cleanProjId = isInbox ? null : targetProjId;
    const p = !isInbox ? projects.find((x) => x.id === cleanProjId) : null;
    setTasks((prev) =>
      prev.map((t) =>
        idSet.has(t.id)
          ? { ...t, projectId: cleanProjId, projectName: p?.name || null }
          : t
      )
    );

    try {
      if (backendMode === 'bridge') {
        await Promise.all(
          ids.map((id) =>
            fetch(`${bridgeUrl}/api/tasks/${id}`, {
              method: 'PATCH',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ projectId: cleanProjId, clearProject: isInbox }),
            })
          )
        );
      } else {
        await Promise.all(
          ids.map((id) =>
            client.updateTask(workspaceId, id, {
              projectId: cleanProjId,
              clearProject: isInbox,
            })
          )
        );
      }
      loadData();
    } catch (err) {
      setErrorMessage(err.message);
      loadData();
    }
  };

  const handleReorderTask = async (draggedIdOrIds, targetTaskId, position) => {
    if (!canEditWorkspace) return;
    const rawIds = Array.isArray(draggedIdOrIds) ? draggedIdOrIds : [draggedIdOrIds];
    const draggedIds = rawIds.filter((id) => id !== targetTaskId);
    if (draggedIds.length === 0) return;
    const draggedSet = new Set(draggedIds);

    const list = [...filteredTasks];
    const draggedTasks = list.filter((t) => draggedSet.has(t.id));
    if (draggedTasks.length === 0) return;
    const remaining = list.filter((t) => !draggedSet.has(t.id));
    let insertIdx = remaining.findIndex((t) => t.id === targetTaskId);
    if (insertIdx === -1) return;
    if (position === 'bottom') {
      insertIdx += 1;
    }
    remaining.splice(insertIdx, 0, ...draggedTasks);

    let prevKey = insertIdx > 0 ? remaining[insertIdx - 1]?.sortKey || null : null;
    const nextKey =
      insertIdx + draggedTasks.length < remaining.length
        ? remaining[insertIdx + draggedTasks.length]?.sortKey || null
        : null;

    const newKeys = new Map();
    draggedTasks.forEach((dt) => {
      const k = fractionalIndexBetween(prevKey, nextKey);
      newKeys.set(dt.id, k);
      prevKey = k;
    });

    setTasks((prev) =>
      prev.map((t) => (newKeys.has(t.id) ? { ...t, sortKey: newKeys.get(t.id) } : t))
    );

    try {
      if (backendMode === 'bridge') {
        await Promise.all(
          draggedTasks.map((dt) =>
            fetch(`${bridgeUrl}/api/tasks/${dt.id}`, {
              method: 'PATCH',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ sortKey: newKeys.get(dt.id) }),
            })
          )
        );
      } else {
        await Promise.all(
          draggedTasks.map((dt) =>
            client.updateTask(workspaceId, dt.id, { sortKey: newKeys.get(dt.id) })
          )
        );
      }
      loadData();
    } catch (err) {
      setErrorMessage(err.message);
      loadData();
    }
  };

  const handleMoveProjectToRoot = async (draggedProjId) => {
    if (!canEditWorkspace) return;
    const dragged = projects.find((p) => p.id === draggedProjId);
    if (!dragged) return;

    // Calculate sortKey among root projects
    const rootProjects = projects
      .filter((p) => !(p.effectiveParentId || p.parent?.id) && p.id !== draggedProjId)
      .sort(compareProjects);
    const lastRoot = rootProjects[rootProjects.length - 1];
    const newSortKey = fractionalIndexBetween(lastRoot?.sortKey || null, null);

    setProjects((prev) =>
      prev.map((p) =>
        p.id === draggedProjId
          ? { ...p, effectiveParentId: null, parent: null, sortKey: newSortKey }
          : p
      )
    );

    try {
      if (backendMode === 'bridge') {
        await fetch(`${bridgeUrl}/api/projects/${draggedProjId}`, {
          method: 'PATCH',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ clearParent: true, sortKey: newSortKey }),
        });
      } else {
        await client.updateProject(workspaceId, draggedProjId, {
          clearParent: true,
          sortKey: newSortKey,
        });
      }
      loadData();
    } catch (err) {
      setErrorMessage(err.message);
      loadData();
    }
  };

  const handleReorderProject = async (draggedProjId, targetProjId, position) => {
    if (!canEditWorkspace) return;
    if (draggedProjId === targetProjId) return;

    const draggedProj = projects.find((p) => p.id === draggedProjId);
    const targetProj = projects.find((p) => p.id === targetProjId);
    if (!draggedProj || !targetProj) return;

    // Prevent cycle: cannot drop a project into itself or any of its descendants
    if (isDescendantOf(targetProjId, draggedProjId, projects)) {
      return;
    }

    if (position === 'inside') {
      // Nest draggedProj directly inside targetProj
      setCollapsedProjects((prev) => ({ ...prev, [targetProjId]: false }));

      const existingChildren = projects
        .filter((p) => {
          const parentId = p.effectiveParentId || p.parent?.id;
          return parentId === targetProjId && p.id !== draggedProjId;
        })
        .sort(compareProjects);

      const lastChild = existingChildren[existingChildren.length - 1];
      const newSortKey = fractionalIndexBetween(lastChild?.sortKey || null, null);

      setProjects((prev) =>
        prev.map((p) =>
          p.id === draggedProjId
            ? {
                ...p,
                effectiveParentId: targetProjId,
                parent: { id: targetProjId, name: targetProj.name },
                sortKey: newSortKey,
              }
            : p
        )
      );

      try {
        if (backendMode === 'bridge') {
          await fetch(`${bridgeUrl}/api/projects/${draggedProjId}`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ parentId: targetProjId, sortKey: newSortKey }),
          });
        } else {
          await client.updateProject(workspaceId, draggedProjId, {
            parentId: targetProjId,
            sortKey: newSortKey,
          });
        }
        loadData();
      } catch (err) {
        setErrorMessage(err.message);
        loadData();
      }
      return;
    }

    // position === 'top' or 'bottom': Place as SIBLING of targetProj!
    const targetParentId = targetProj.effectiveParentId || targetProj.parent?.id || null;

    const siblings = projects
      .filter((p) => {
        const pParent = p.effectiveParentId || p.parent?.id || null;
        return pParent === targetParentId && p.id !== draggedProjId;
      })
      .sort(compareProjects);

    const targetIdx = siblings.findIndex((p) => p.id === targetProjId);
    let prevProj = null;
    let nextProj = null;

    if (position === 'top') {
      prevProj = targetIdx > 0 ? siblings[targetIdx - 1] : null;
      nextProj = targetIdx !== -1 ? siblings[targetIdx] : null;
    } else {
      // bottom
      prevProj = targetIdx !== -1 ? siblings[targetIdx] : null;
      nextProj = targetIdx < siblings.length - 1 ? siblings[targetIdx + 1] : null;
    }

    let prevKey = prevProj?.sortKey || null;
    let nextKey = nextProj?.sortKey || null;

    // Edge case: if prevProj and nextProj have identical sortKeys
    if (prevKey && nextKey && prevKey === nextKey) {
      if (position === 'top') {
        prevKey = null;
      } else {
        nextKey = null;
      }
    }

    const newSortKey = fractionalIndexBetween(prevKey, nextKey);

    setProjects((prev) =>
      prev.map((p) =>
        p.id === draggedProjId
          ? {
              ...p,
              effectiveParentId: targetParentId,
              parent: targetParentId ? { id: targetParentId } : null,
              sortKey: newSortKey,
            }
          : p
      )
    );

    try {
      const updatePayload = {
        sortKey: newSortKey,
      };
      if (targetParentId) {
        updatePayload.parentId = targetParentId;
      } else {
        updatePayload.clearParent = true;
      }

      if (backendMode === 'bridge') {
        await fetch(`${bridgeUrl}/api/projects/${draggedProjId}`, {
          method: 'PATCH',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(updatePayload),
        });
      } else {
        await client.updateProject(workspaceId, draggedProjId, updatePayload);
      }
      loadData();
    } catch (err) {
      setErrorMessage(err.message);
      loadData();
    }
  };

  const compareFilters = (a, b) => {
    const sa = a.sortKey || '';
    const sb = b.sortKey || '';
    if (sa !== sb) return sa < sb ? -1 : 1;
    const ca = a.createdAt || '';
    const cb = b.createdAt || '';
    if (ca !== cb) return ca < cb ? -1 : 1;
    return (a.name || '').localeCompare(b.name || '');
  };

  const handleReorderFilter = async (draggedFilterId, targetFilterId, position) => {
    if (!canEditWorkspace) return;
    if (draggedFilterId === targetFilterId) return;

    const draggedFilter = workspaceFilters.find((f) => f.id === draggedFilterId);
    if (!draggedFilter) return;

    const ordered = workspaceFilters
      .filter((f) => f.id !== draggedFilterId)
      .sort(compareFilters);
    const targetIdx = ordered.findIndex((f) => f.id === targetFilterId);
    if (targetIdx === -1) return;

    const insertIdx = position === 'top' ? targetIdx : targetIdx + 1;
    const prevFilter = insertIdx > 0 ? ordered[insertIdx - 1] : null;
    const nextFilter = insertIdx < ordered.length ? ordered[insertIdx] : null;

    const prevKey = prevFilter?.sortKey || null;
    const nextKey = nextFilter?.sortKey || null;
    const needsReindex =
      ordered.some((f) => !f.sortKey) ||
      Boolean(prevKey && nextKey && prevKey >= nextKey);

    let updates = [];
    if (needsReindex) {
      const desiredOrder = [
        ...ordered.slice(0, insertIdx),
        draggedFilter,
        ...ordered.slice(insertIdx),
      ];
      let lastKey = null;
      const reindexed = desiredOrder.map((f) => {
        const nextSortKey = fractionalIndexBetween(lastKey, null);
        lastKey = nextSortKey;
        if (f.sortKey !== nextSortKey) {
          updates.push({ id: f.id, sortKey: nextSortKey });
        }
        return { ...f, sortKey: nextSortKey };
      });
      setWorkspaceFilters(reindexed);
    } else {
      const newSortKey = fractionalIndexBetween(prevKey, nextKey);
      updates = [{ id: draggedFilterId, sortKey: newSortKey }];
      setWorkspaceFilters((prev) =>
        prev
          .map((f) => (f.id === draggedFilterId ? { ...f, sortKey: newSortKey } : f))
          .sort(compareFilters)
      );
    }

    try {
      await Promise.all(
        updates.map(({ id, sortKey }) =>
          client.updateFilter(workspaceId, id, { sortKey })
        )
      );
      loadData();
    } catch (err) {
      setErrorMessage(err.message);
      loadData();
    }
  };

  executeDropRef.current = (dragged, target) => {
    if (!canEditWorkspace) return;
    if (!dragged || !target) return;
    const draggedTaskIds = dragged.ids?.length ? dragged.ids : dragged.id;
    if (dragged.type === 'task' && target.type === 'project-target') {
      handleMoveTaskToProject(draggedTaskIds, target.id);
    } else if (dragged.type === 'task' && target.type === 'task') {
      handleReorderTask(draggedTaskIds, target.id, target.position || 'bottom');
    } else if (dragged.type === 'project' && target.type === 'project') {
      handleReorderProject(dragged.id, target.id, target.position || 'inside');
    } else if (dragged.type === 'project' && target.type === 'project-subtree-end') {
      const children = projects
        .filter((p) => {
          const pId = p.effectiveParentId || p.parent?.id;
          return pId === target.parentId && p.id !== dragged.id;
        })
        .sort(compareProjects);
      const lastChild = children[children.length - 1];
      if (lastChild) {
        handleReorderProject(dragged.id, lastChild.id, 'bottom');
      } else {
        handleReorderProject(dragged.id, target.parentId, 'inside');
      }
    } else if (dragged.type === 'project' && target.type === 'root-projects') {
      handleMoveProjectToRoot(dragged.id);
    } else if (dragged.type === 'project' && target.type === 'task-reassign') {
      handleMoveTaskToProject(target.id, dragged.id);
    } else if (dragged.type === 'filter' && target.type === 'filter') {
      handleReorderFilter(dragged.id, target.id, target.position || 'bottom');
    } else if (dragged.type === 'task' && target.type === 'label-target') {
      handleToggleTaskLabel(draggedTaskIds, target.id);
    } else if (dragged.type === 'label' && target.type === 'task-label') {
      const targetIds =
        selectedTaskIds.has(target.id) && selectedTaskIds.size > 1
          ? Array.from(selectedTaskIds)
          : target.id;
      handleToggleTaskLabel(targetIds, dragged.id);
    }
  };

  const renderTaskItem = (task) => {
    const isDragOver = dragOverTarget?.type === 'task' && dragOverTarget?.id === task.id;
    const isProjectAssignTarget =
      (dragOverTarget?.type === 'task-reassign' || dragOverTarget?.type === 'task-label') &&
      dragOverTarget?.id === task.id;
    const isDragging =
      draggedItem?.type === 'task' &&
      (draggedItem.ids ? draggedItem.ids.includes(task.id) : draggedItem.id === task.id);
    const isMultiSelected = selectedTaskIds.has(task.id);

    return (
      <div
        key={task.id}
        className={`task-item ${editingTaskId === task.id ? 'selected' : ''} ${
          isMultiSelected ? 'multi-selected' : ''
        } ${contextMenu?.task?.id === task.id ? 'has-menu-open' : ''} ${
          isDragging ? 'is-dragging' : ''
        } ${isDragOver && dragOverTarget.position === 'top' ? 'drop-indicator-top' : ''} ${
          isDragOver && dragOverTarget.position === 'bottom' ? 'drop-indicator-bottom' : ''
        } ${isProjectAssignTarget ? 'drop-target-task' : ''} ${
          completingTaskIds.has(task.id) ? 'task-completing' : ''
        } ${createdTaskIds.has(task.id) ? 'task-created' : ''}`}
        data-drag-task-id={task.id}
        onClick={(e) => {
          if (touchJustDraggedRef.current) return;
          const isCtrl = e.ctrlKey || e.metaKey;
          if (e.shiftKey) {
            e.preventDefault();
            const anchorId = lastSelectedTaskIdRef.current || editingTaskId || task.id;
            const aIdx = visibleOrderedTaskIds.indexOf(anchorId);
            const bIdx = visibleOrderedTaskIds.indexOf(task.id);
            const rangeIds =
              aIdx !== -1 && bIdx !== -1
                ? visibleOrderedTaskIds.slice(Math.min(aIdx, bIdx), Math.max(aIdx, bIdx) + 1)
                : [task.id];
            const next = isCtrl ? new Set([...selectedTaskIds, ...rangeIds]) : new Set(rangeIds);
            setSelectedTaskIds(next);
            if (!lastSelectedTaskIdRef.current) {
              lastSelectedTaskIdRef.current = anchorId;
            }
            if (next.size > 1) {
              beginClosingTaskPanel();
              setEditingTaskId(null);
            }
            return;
          }
          if (isCtrl) {
            e.preventDefault();
            const next = new Set(selectedTaskIds);
            if (next.has(task.id)) {
              next.delete(task.id);
            } else {
              next.add(task.id);
            }
            setSelectedTaskIds(next);
            lastSelectedTaskIdRef.current = task.id;
            if (next.size > 1) {
              beginClosingTaskPanel();
              setEditingTaskId(null);
            }
            return;
          }
          setSelectedTaskIds(new Set([task.id]));
          lastSelectedTaskIdRef.current = task.id;
          handleSelectTask(task.id);
        }}
        onContextMenu={(e) => {
          if (!canEditWorkspace) return;
          e.preventDefault();
          e.stopPropagation();
          if (selectedTaskIds.has(task.id) && selectedTaskIds.size > 1) {
            const selectedList = tasks.filter((t) => selectedTaskIds.has(t.id));
            setContextMenu({
              task,
              tasks: selectedList,
              x: e.clientX,
              y: e.clientY,
            });
          } else {
            setSelectedTaskIds(new Set([task.id]));
            lastSelectedTaskIdRef.current = task.id;
            setContextMenu({
              task,
              tasks: [task],
              x: e.clientX,
              y: e.clientY,
            });
          }
        }}
        onTouchStart={(e) => {
          if (!canEditWorkspace) return;
          const dragIds =
            selectedTaskIds.has(task.id) && selectedTaskIds.size > 1
              ? Array.from(selectedTaskIds)
              : [task.id];
          handleTouchStart(e, {
            type: 'task',
            id: task.id,
            ids: dragIds,
            title: dragIds.length > 1 ? `${dragIds.length} tasks` : task.title,
            sortKey: task.sortKey,
            projectId: task.projectId,
          });
        }}
        onTouchEnd={handleTouchEndClean}
        onTouchCancel={handleTouchEndClean}
        draggable={canEditWorkspace}
        onDragStart={(e) => {
          e.stopPropagation();
          const dragIds =
            selectedTaskIds.has(task.id) && selectedTaskIds.size > 1
              ? Array.from(selectedTaskIds)
              : [task.id];
          e.dataTransfer.setData(
            'text/plain',
            JSON.stringify({ type: 'task', id: task.id, ids: dragIds })
          );
          e.dataTransfer.effectAllowed = 'copyMove';
          if (dragIds.length > 1 && e.dataTransfer.setDragImage) {
            const rect = e.currentTarget.getBoundingClientRect();
            const ghost = e.currentTarget.cloneNode(true);
            ghost.style.position = 'fixed';
            ghost.style.top = '-9999px';
            ghost.style.left = '-9999px';
            ghost.style.width = `${rect.width}px`;
            ghost.style.background = 'var(--bg-card)';
            ghost.style.borderRadius = '8px';
            ghost.style.boxShadow = '0 8px 20px rgba(0, 0, 0, 0.22)';
            ghost.style.overflow = 'visible';
            ghost.style.margin = '0';
            const badge = document.createElement('span');
            badge.className = 'task-drag-count-badge';
            badge.textContent = `+${dragIds.length - 1}`;
            ghost.appendChild(badge);
            document.body.appendChild(ghost);
            e.dataTransfer.setDragImage(ghost, Math.min(40, rect.width / 2), rect.height / 2);
            requestAnimationFrame(() => ghost.remove());
          }
          setDraggedItem({
            type: 'task',
            id: task.id,
            ids: dragIds,
            title: dragIds.length > 1 ? `${dragIds.length} tasks` : task.title,
            sortKey: task.sortKey,
            projectId: task.projectId,
          });
        }}
        onDragOver={(e) => {
          e.preventDefault();
          e.stopPropagation();
          if (draggedItem?.type === 'project') {
            // Dragging project over a task to reassign the task to that project!
            setDragOverTarget({ type: 'task-reassign', id: task.id });
            e.dataTransfer.dropEffect = 'move';
          } else if (draggedItem?.type === 'label') {
            // Dragging label over a task to apply that label!
            setDragOverTarget({ type: 'task-label', id: task.id });
            e.dataTransfer.dropEffect = 'copy';
          } else if (
            draggedItem?.type === 'task' &&
            !(draggedItem.ids ? draggedItem.ids.includes(task.id) : draggedItem.id === task.id)
          ) {
            // Reordering tasks
            const rect = e.currentTarget.getBoundingClientRect();
            const relY = e.clientY - rect.top;
            const pos = relY < rect.height / 2 ? 'top' : 'bottom';
            setDragOverTarget({ type: 'task', id: task.id, position: pos });
            e.dataTransfer.dropEffect = 'move';
          }
        }}
        onDragLeave={(e) => {
          e.stopPropagation();
          if (dragOverTarget?.id === task.id) {
            setDragOverTarget(null);
          }
        }}
        onDrop={(e) => {
          e.preventDefault();
          e.stopPropagation();
          if (draggedItem?.type === 'project') {
            // Project dragged over task -> Reassign task(s) to project!
            const targetIds =
              selectedTaskIds.has(task.id) && selectedTaskIds.size > 1
                ? Array.from(selectedTaskIds)
                : task.id;
            handleMoveTaskToProject(targetIds, draggedItem.id);
          } else if (draggedItem?.type === 'label') {
            // Label dragged over task -> Toggle label on task(s)!
            const targetIds =
              selectedTaskIds.has(task.id) && selectedTaskIds.size > 1
                ? Array.from(selectedTaskIds)
                : task.id;
            handleToggleTaskLabel(targetIds, draggedItem.id);
          } else if (
            draggedItem?.type === 'task' &&
            !(draggedItem.ids ? draggedItem.ids.includes(task.id) : draggedItem.id === task.id)
          ) {
            // Task(s) dragged over task -> Reorder!
            handleReorderTask(
              draggedItem.ids?.length ? draggedItem.ids : draggedItem.id,
              task.id,
              dragOverTarget?.position || 'bottom'
            );
          }
          setDraggedItem(null);
          setDragOverTarget(null);
        }}
        onDragEnd={() => {
          setDraggedItem(null);
          setDragOverTarget(null);
        }}
      >
        <div
          className="task-checkbox-container"
          style={!canEditWorkspace ? { cursor: 'default' } : undefined}
          title={!canEditWorkspace ? 'View-only workspace' : undefined}
          onClick={(e) => {
            e.stopPropagation();
            if (canEditWorkspace) {
              handleToggleComplete(task);
            }
          }}
        >
          <div
            className={`task-checkbox priority-${task.priority || 4} ${
              task.isCompleted ? 'checked' : ''
            }`}
          >
            {task.isCompleted && (
              <svg width="10" height="10" viewBox="0 0 24 24" fill="none">
                <path
                  d="M5 13l4 4L19 7"
                  stroke="#ffffff"
                  strokeWidth="3"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                />
              </svg>
            )}
          </div>
        </div>

        <div className="task-body">
          <div className={`task-title ${task.isCompleted ? 'completed' : ''}`}>
            {task.title}
          </div>

          <div className="task-meta">
            {task.dueDate && (() => {
              const dueValue = task.due?.datetime || task.dueDate;
              const dueColor = getDateUrgencyColor(dueValue, '#058527');
              const dueUrgency = getDateUrgencyTooltip(dueValue, 'due');
              const recLabel = task.recurrence ? formatRecurrenceRule(task.recurrence) : '';
              const dueTitle = task.recurrence
                ? `${dueUrgency} • Repeats: ${recLabel || 'Recurring'}`
                : dueUrgency || 'Due Date';
              return (
                <span
                  className="task-due"
                  style={{ color: dueColor }}
                  title={dueTitle}
                >
                  {task.recurrence ? (
                    <span style={{ fontSize: 11, marginRight: 2 }} title={`Repeats: ${recLabel}`}>🔁</span>
                  ) : (
                    <TodayCalendarIcon size={12} color={dueColor} />
                  )}
                  {formatDisplayDateTime(task.dueDate, task.due?.datetime, task.due?.timezone)}
                </span>
              );
            })()}

            {task.deadline && (() => {
              const dlColor = getDateUrgencyColor(task.deadline, '#d1453b');
              const dlUrgency = getDateUrgencyTooltip(task.deadline, 'deadline') || 'Hard Deadline Cutoff';
              const dlBg =
                dlColor === '#058527'
                  ? 'rgba(5, 133, 39, 0.10)'
                  : dlColor === '#d97706'
                  ? 'rgba(217, 119, 6, 0.12)'
                  : 'rgba(209, 69, 59, 0.10)';
              return (
                <span
                  className="task-deadline"
                  style={{ color: dlColor, background: dlBg }}
                  title={dlUrgency}
                >
                  <DeadlineIcon size={12} color={dlColor} />
                  {formatDisplayDateTime(task.deadline)}
                </span>
              );
            })()}

            {task.projectName && currentView !== task.projectId && (
              <span
                className="task-tag"
                style={{ cursor: 'pointer' }}
                onClick={(e) => {
                  e.stopPropagation();
                  handleNavigate(task.projectId);
                }}
              >
                <AtIcon size={12} color={getProjectColor(task.projectId)} />
                {task.projectName}
              </span>
            )}

            {task.priority && task.priority < 4 && (
              <span className="task-tag">
                <PriorityFlagIcon priority={task.priority} size={12} />
                {PRIORITY_META[task.priority]?.short}
              </span>
            )}

            {(task.labels || []).map((l) => {
              const color = labelColorMap[l.toLowerCase()];
              return (
                <span
                  key={l}
                  className="task-tag"
                  style={
                    color
                      ? {
                          color,
                          borderColor: `${color}44`,
                          backgroundColor: `${color}14`,
                        }
                      : {}
                  }
                >
                  #{l}
                </span>
              );
            })}
          </div>
        </div>
      </div>
    );
  };

  if (backendMode !== 'bridge' && !currentUser) {
    return (
      <AuthScreen authScreenError={authScreenError} authScreenForm={authScreenForm} authScreenLoading={authScreenLoading} authScreenTab={authScreenTab} authStatus={authStatus} backendMode={backendMode} checkAuthInitial={checkAuthInitial} currentUser={currentUser} handleAuthScreenLogin={handleAuthScreenLogin} handleAuthScreenSignup={handleAuthScreenSignup} handleAuthScreenToken={handleAuthScreenToken} serverConnectionError={serverConnectionError} serverUrl={serverUrl} setAuthScreenError={setAuthScreenError} setAuthScreenForm={setAuthScreenForm} setAuthScreenTab={setAuthScreenTab} setServerConnectionError={setServerConnectionError} setServerUrl={setServerUrl} setShowSettingsModal={setShowSettingsModal} />
    );
  }

  return (
    <div
      className="app-container"
      onClick={(e) => {
        if (
          (selectedTaskIds.size > 0 || editingTaskId) &&
          !e.target.closest(
            '.task-item, .task-detail-panel, .task-context-menu, .modal-overlay, .sidebar, .app-header, .task-composer, .view-menu-dropdown, button, a, input, select, textarea'
          )
        ) {
          if (selectedTaskIds.size > 0) setSelectedTaskIds(new Set());
          if (editingTaskId) handleCloseTaskDetail();
        }
      }}
    >
      <AppHeader apiToken={apiToken} authStatus={authStatus} backendMode={backendMode} currentUser={currentUser} handleNavigate={handleNavigate} handleOpenWorkspaceMembersModal={handleOpenWorkspaceMembersModal} handleSelectWorkspace={handleSelectWorkspace} handleSync={handleSync} handleToggleSidebar={handleToggleSidebar} isSyncing={isSyncing} isWorkspaceMenuOpen={isWorkspaceMenuOpen} mobileSearchOpen={mobileSearchOpen} openAuthModal={openAuthModal} searchQuery={searchQuery} setIsWorkspaceMenuOpen={setIsWorkspaceMenuOpen} setMobileSearchOpen={setMobileSearchOpen} setSearchQuery={handleSearchQueryChange} setShowNewWorkspaceModal={setShowNewWorkspaceModal} setShowSettingsModal={setShowSettingsModal} syncWatermark={syncWatermark} tasks={tasks} workspaceId={workspaceId} workspaceMenuRef={workspaceMenuRef} workspaceMeta={workspaceMeta} workspacesList={workspacesList} />
      <Sidebar allLabels={allLabels} apiToken={apiToken} authStatus={authStatus} backendMode={backendMode} canEditWorkspace={canEditWorkspace} currentUser={currentUser} currentView={currentView} deletedTasks={deletedTasks} dragOverTarget={dragOverTarget} draggedItem={draggedItem} handleCloseMobileSidebar={handleCloseMobileSidebar} handleMoveProjectToRoot={handleMoveProjectToRoot} handleMoveTaskToProject={handleMoveTaskToProject} handleNavigate={handleNavigate} handleOpenWorkspaceMembersModal={handleOpenWorkspaceMembersModal} handleSelectWorkspace={handleSelectWorkspace} handleToggleTaskLabel={handleToggleTaskLabel} handleTouchEndClean={handleTouchEndClean} handleTouchStart={handleTouchStart} isSidebarWorkspaceOpen={isSidebarWorkspaceOpen} onAddFilter={() => { setEditingFilter(null); setFilterModalInitialQuery(''); setFilterModalError(''); setShowFilterModal(true); }} onFilterContextMenu={setFilterContextMenu} onReorderFilter={handleReorderFilter} onAddLabel={() => setShowLabelModal(true)} onLabelContextMenu={setLabelContextMenu} onOpenAddTaskModal={() => setShowAddTaskModal(true)} onOpenImportModal={() => setShowImportModal(true)} openAuthModal={openAuthModal} projectTree={projectTree} projects={projects} renderProjectNode={renderProjectNode} searchQuery={searchQuery} setDragOverTarget={setDragOverTarget} setDraggedItem={setDraggedItem} setIsSidebarWorkspaceOpen={setIsSidebarWorkspaceOpen} setSearchQuery={handleSearchQueryChange} setShowAddProjectModal={setShowAddProjectModal} setShowNewWorkspaceModal={setShowNewWorkspaceModal} setShowSettingsModal={setShowSettingsModal} sidebarOpen={sidebarOpen} sidebarWorkspaceRef={sidebarWorkspaceRef} syncWatermark={syncWatermark} tasks={tasks} touchJustDraggedRef={touchJustDraggedRef} workspaceFilters={workspaceFilters} viewCounts={viewCounts} workspaceId={workspaceId} workspaceMeta={workspaceMeta} workspacesList={workspacesList} />
      <MainContent activeSavedFilter={activeSavedFilter} allLabels={allLabels} canEditWorkspace={canEditWorkspace} collapsedGroups={collapsedGroups} completedTasksInView={completedTasksInView} currentProject={currentProject} currentView={currentView} deletedTasks={deletedTasks} errorMessage={errorMessage} filterError={filterError} filteredTasks={filteredTasks} groupBy={groupBy} handleCreateTask={handleCreateTask} handleCreateWorkspaceLabel={handleCreateWorkspaceLabel} handleNavigate={handleNavigate} handleRestoreTask={handleRestoreTask} handleToggleNewTaskLabel={handleToggleNewTaskLabel} isAddingTask={isAddingTask} isCompletedSectionCollapsed={isCompletedSectionCollapsed} isNewTaskLabelSelectorOpen={isNewTaskLabelSelectorOpen} isViewMenuOpen={isViewMenuOpen} labelColorMap={labelColorMap} newTaskDesc={newTaskDesc} newTaskLabelSelectorRef={newTaskLabelSelectorRef} newTaskLabelTriggerBtnRef={newTaskLabelTriggerBtnRef} newTaskLabels={newTaskLabels} newTaskPriority={newTaskPriority} newTaskProject={newTaskProject} newTaskTitle={newTaskTitle} onSaveSearchAsFilter={(q) => { setEditingFilter(null); setFilterModalInitialQuery(q); setFilterModalError(''); setShowFilterModal(true); }} projectBreadcrumbs={projectBreadcrumbs} projects={projects} renderTaskItem={renderTaskItem} searchQuery={searchQuery} setErrorMessage={setErrorMessage} setFilterContextMenu={setFilterContextMenu} setIsAddingTask={setIsAddingTask} setIsCompletedSectionCollapsed={setIsCompletedSectionCollapsed} setIsNewTaskLabelSelectorOpen={setIsNewTaskLabelSelectorOpen} setIsViewMenuOpen={setIsViewMenuOpen} setNewTaskDesc={setNewTaskDesc} setNewTaskLabels={setNewTaskLabels} setNewTaskPriority={setNewTaskPriority} setNewTaskProject={setNewTaskProject} setNewTaskTitle={setNewTaskTitle} setProjectContextMenu={setProjectContextMenu} setSearchQuery={handleSearchQueryChange} showCompletedTasks={showCompletedTasks} sortBy={sortBy} sortDirection={sortDirection} taskGroups={taskGroups} tasks={tasks} toggleGroupCollapse={toggleGroupCollapse} toggleShowCompletedTasks={toggleShowCompletedTasks} toggleSortDirection={toggleSortDirection} updateGroupBy={updateGroupBy} updateSortBy={updateSortBy} viewMenuBtnRef={viewMenuBtnRef} viewMenuRef={viewMenuRef} />
      <TaskDetailPanel allLabels={allLabels} apiToken={apiToken} backendMode={backendMode} bridgeUrl={bridgeUrl} canEditWorkspace={canEditWorkspace} canManageWorkspaceMembers={canManageWorkspaceMembers} client={client} closingTimerRef={closingTimerRef} currentUser={currentUser} editProjectColor={editProjectColor} editProjectDesc={editProjectDesc} editProjectName={editProjectName} editProjectParent={editProjectParent} editingProject={editingProject} editingTask={editingTask} fetchWorkspaceMembers={fetchWorkspaceMembers} handleCloseTaskDetail={handleCloseTaskDetail} handleCreateProject={handleCreateProject} handleCreateWorkspace={handleCreateWorkspace} handleCreateWorkspaceLabel={handleCreateWorkspaceLabel} handleDeleteProject={handleDeleteProject} handleDeleteTask={handleDeleteTask} handleInstallClick={handleInstallClick} handleInviteMember={handleInviteMember} handleUpdateTask={handleUpdateTask} handleRemoveMember={handleRemoveMember} handleSaveCustomRecurrence={handleSaveCustomRecurrence} handleSaveDescription={handleSaveDescription} handleToggleComplete={handleToggleComplete} handleToggleTaskLabel={handleToggleTaskLabel} handleUpdateMemberRole={handleUpdateMemberRole} handleUpdateProject={handleUpdateProject} installPrompt={installPrompt} inviteForm={inviteForm} isClosingTask={isClosingTask} isEditingDesc={isEditingDesc} isInvitingMember={isInvitingMember} isLabelSelectorOpen={isLabelSelectorOpen} isStandalone={isStandalone} labelColorMap={labelColorMap} labelSelectorRef={labelSelectorRef} labelTriggerBtnRef={labelTriggerBtnRef} loadData={loadData} loadingMembers={loadingMembers} memberActionError={memberActionError} memberActionSuccess={memberActionSuccess} newProjectColor={newProjectColor} newProjectDesc={newProjectDesc} newProjectName={newProjectName} newProjectParent={newProjectParent} newWorkspaceName={newWorkspaceName} projects={projects} serverUrl={serverUrl} setApiToken={setApiToken} setBackendMode={setBackendMode} setBridgeUrl={setBridgeUrl} setClosingTask={setClosingTask} setCustomRecurrenceTask={setCustomRecurrenceTask} setEditProjectColor={setEditProjectColor} setEditProjectDesc={setEditProjectDesc} setEditProjectName={setEditProjectName} setEditProjectParent={setEditProjectParent} setEditingProject={setEditingProject} setErrorMessage={setErrorMessage} setInviteForm={setInviteForm} setIsEditingDesc={setIsEditingDesc} setIsLabelSelectorOpen={setIsLabelSelectorOpen} setNewProjectColor={setNewProjectColor} setNewProjectDesc={setNewProjectDesc} setNewProjectName={setNewProjectName} setNewProjectParent={setNewProjectParent} setNewWorkspaceName={setNewWorkspaceName} setServerUrl={setServerUrl} setShowAddProjectModal={setShowAddProjectModal} setShowApiToken={setShowApiToken} setShowNewWorkspaceModal={setShowNewWorkspaceModal} setShowSettingsModal={setShowSettingsModal} setTzOverride={setTzOverride} setShowWorkspaceMembersModal={setShowWorkspaceMembersModal} setTasks={setTasks} setWorkspaceId={setWorkspaceId} showAddProjectModal={showAddProjectModal} showApiToken={showApiToken} showNewWorkspaceModal={showNewWorkspaceModal} showSettingsModal={showSettingsModal} tzOverride={tzOverride} showWorkspaceMembersModal={showWorkspaceMembersModal} tasks={tasks} validEditParentCandidates={validEditParentCandidates} workspaceId={workspaceId} workspaceMembers={workspaceMembers} workspaceMeta={workspaceMeta} workspacesList={workspacesList} />
      {/* Touch Drag & Drop floating ghost preview */}
      {touchDragActive && touchGhostItem && (
        <div
          className="touch-drag-ghost"
          style={{
            left: `${touchDragPos.x}px`,
            top: `${touchDragPos.y}px`,
          }}
        >
          {touchGhostItem.type === 'project' ? (
            <AtIcon size={16} color={getProjectColor(touchGhostItem.id)} />
          ) : touchGhostItem.type === 'label' ? (
            <HashIcon size={16} color={touchGhostItem.color || '#eb8909'} />
          ) : (
            <GripIcon size={16} />
          )}
          <span className="ghost-title">
            {touchGhostItem.type === 'label'
              ? `#${touchGhostItem.name}`
              : touchGhostItem.title || touchGhostItem.name || 'Moving...'}
          </span>
          {touchGhostItem.ids?.length > 1 && (
            <span className="task-drag-count-badge">+{touchGhostItem.ids.length - 1}</span>
          )}
        </div>
      )}

      {/* Custom Recurrence Modal */}
      {customRecurrenceTask && (
        <CustomRecurrenceModal
          task={customRecurrenceTask}
          onClose={() => setCustomRecurrenceTask(null)}
          onSave={handleSaveCustomRecurrence}
        />
      )}

      {/* Saved Filter Modal */}
      <FilterModal
        isOpen={showFilterModal}
        onClose={() => {
          setShowFilterModal(false);
          setEditingFilter(null);
          setFilterModalError('');
        }}
        onSave={handleSaveFilter}
        editingFilter={editingFilter}
        initialQuery={filterModalInitialQuery}
        errorMessage={filterModalError}
      />

      {/* Task Context Menu */}
      {contextMenu && canEditWorkspace && (
        <TaskContextMenu
          menu={contextMenu}
          onClose={() => setContextMenu(null)}
          onEdit={(taskId) => handleSelectTask(taskId)}
          onUpdateTask={handleUpdateTask}
          onMoveToProject={handleMoveTaskToProject}
          onDuplicate={handleDuplicateTask}
          onDelete={handleDeleteTask}
          onCustomRecurrence={(t) => setCustomRecurrenceTask(t)}
          projects={projects}
        />
      )}

      {/* Project Context Menu */}
      {projectContextMenu && canEditWorkspace && (
        <ProjectContextMenu
          menu={projectContextMenu}
          onClose={() => setProjectContextMenu(null)}
          onEdit={handleOpenEditProject}
          onCreateNested={(parentId) => {
            setNewProjectParent(parentId);
            setShowAddProjectModal(true);
          }}
          onChangeColor={handleSetProjectColor}
          onMoveProject={handleMoveProject}
          onDelete={handleDeleteProject}
          projects={projects}
          projectColors={projectColors}
        />
      )}

      {/* Filter Context Menu */}
      {filterContextMenu && canEditWorkspace && (
        <FilterContextMenu
          menu={filterContextMenu}
          onClose={() => setFilterContextMenu(null)}
          onEdit={(flt) => {
            setEditingFilter(flt);
            setFilterModalInitialQuery('');
            setFilterModalError('');
            setShowFilterModal(true);
          }}
          onChangeColor={handleChangeFilterColor}
          onDelete={handleDeleteFilter}
        />
      )}

      {/* Label Context Menu */}
      {labelContextMenu && canEditWorkspace && (
        <LabelContextMenu
          menu={labelContextMenu}
          onClose={() => setLabelContextMenu(null)}
          onChangeColor={handleChangeLabelColor}
          onDelete={handleDeleteLabel}
        />
      )}

      {/* Add Label Modal */}
      <LabelModal
        isOpen={showLabelModal}
        onClose={() => setShowLabelModal(false)}
        onSave={(name, color) => handleCreateWorkspaceLabel(name, color)}
      />

      {/* Import Modal */}
      <ImportModal
        isOpen={showImportModal}
        onClose={() => setShowImportModal(false)}
        workspaceId={workspaceId}
        workspaceMeta={workspaceMeta}
        apiClient={client}
        onImportComplete={async () => {
          await handleSync();
          await loadData();
        }}
      />

      {/* Global Add Task Modal */}
      <AddTaskModal
        isOpen={showAddTaskModal}
        onClose={() => setShowAddTaskModal(false)}
        projects={projects}
        allLabels={allLabels}
        labelColorMap={labelColorMap}
        currentProject={currentProject}
        handleCreateWorkspaceLabel={handleCreateWorkspaceLabel}
        onCreateTask={createTaskGeneric}
      />

      <AccountModals adminActionLoading={adminActionLoading} adminConfig={adminConfig} adminConfigLoading={adminConfigLoading} adminConfigSuccess={adminConfigSuccess} adminError={adminError} adminLoading={adminLoading} adminNewUserForm={adminNewUserForm} adminNewUserOpen={adminNewUserOpen} adminPasswordError={adminPasswordError} adminPasswordInput={adminPasswordInput} adminPasswordLoading={adminPasswordLoading} adminPasswordModalUser={adminPasswordModalUser} adminSearch={adminSearch} adminUsers={adminUsers} authError={authError} authForm={authForm} authLoading={authLoading} authModalTab={authModalTab} authStatus={authStatus} currentUser={currentUser} fetchAdminUsers={fetchAdminUsers} handleAdminCreateUserSubmit={handleAdminCreateUserSubmit} handleAdminDeleteUser={handleAdminDeleteUser} handleAdminIssueToken={handleAdminIssueToken} handleAdminSetPasswordSubmit={handleAdminSetPasswordSubmit} handleAdminToggleActive={handleAdminToggleActive} handleAdminToggleAdmin={handleAdminToggleAdmin} handleLogout={handleLogout} handleSelfChangePasswordSubmit={handleSelfChangePasswordSubmit} handleSignupSubmit={handleSignupSubmit} handleSwitchUserSubmit={handleSwitchUserSubmit} handleToggleRegistration={handleToggleRegistration} passwordForm={passwordForm} passwordLoading={passwordLoading} passwordMsg={passwordMsg} setAdminNewUserForm={setAdminNewUserForm} setAdminNewUserOpen={setAdminNewUserOpen} setAdminPasswordError={setAdminPasswordError} setAdminPasswordInput={setAdminPasswordInput} setAdminPasswordModalUser={setAdminPasswordModalUser} setAdminSearch={setAdminSearch} setAuthError={setAuthError} setAuthForm={setAuthForm} setAuthModalTab={setAuthModalTab} setPasswordForm={setPasswordForm} setShowAdminModal={setShowAdminModal} setShowAuthModal={setShowAuthModal} setTokenRevealModal={setTokenRevealModal} showAdminModal={showAdminModal} showAuthModal={showAuthModal} tokenRevealModal={tokenRevealModal} />
    </div>
  );
}

export default App;
