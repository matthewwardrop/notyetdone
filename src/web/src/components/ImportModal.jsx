import React, { useState, useRef } from 'react';
import { Modal } from './Modal';
import { UploadIcon, KeyIcon } from '../icons';

export function ImportModal({
  isOpen,
  onClose,
  workspaceId,
  workspaceMeta,
  apiClient,
  onImportComplete,
}) {
  const [importMethod, setImportMethod] = useState('token'); // 'token' | 'file'
  const [todoistToken, setTodoistToken] = useState('');
  const [format, setFormat] = useState('todoist');
  const [jsonText, setJsonText] = useState('');
  const [fileName, setFileName] = useState('');
  const [isUploading, setIsUploading] = useState(false);
  const [error, setError] = useState(null);
  const [result, setResult] = useState(null);
  const fileInputRef = useRef(null);

  const handleFileChange = (e) => {
    const file = e.target.files?.[0];
    if (!file) return;

    setFileName(file.name);
    setError(null);
    setResult(null);

    if (file.name.toLowerCase().includes('todoist')) {
      setFormat('todoist');
    } else if (file.name.toLowerCase().includes('workspace') || file.name.toLowerCase().includes('nyd')) {
      setFormat('json');
    }

    const reader = new FileReader();
    reader.onload = (event) => {
      setJsonText(event.target.result || '');
    };
    reader.onerror = () => {
      setError('Failed to read the selected file.');
    };
    reader.readAsText(file);
  };

  const handleImport = async () => {
    setError(null);
    setResult(null);

    let payload = '';
    let targetFormat = format;

    if (importMethod === 'token') {
      const trimmedToken = todoistToken.trim();
      if (!trimmedToken) {
        setError('Please enter your Todoist API token.');
        return;
      }
      targetFormat = 'todoist';
      payload = JSON.stringify({ api_token: trimmedToken });
    } else {
      const trimmedJson = jsonText.trim();
      if (!trimmedJson) {
        setError('Please select a file or paste JSON data to import.');
        return;
      }
      try {
        JSON.parse(trimmedJson);
      } catch (parseErr) {
        setError(`Invalid JSON syntax: ${parseErr.message}`);
        return;
      }
      payload = trimmedJson;
    }

    setIsUploading(true);

    try {
      const res = await apiClient.importWorkspace(workspaceId, targetFormat, payload);
      setResult(res);
      if (onImportComplete) {
        await onImportComplete();
      }
    } catch (err) {
      setError(err.message || 'Import failed.');
    } finally {
      setIsUploading(false);
    }
  };

  const handleReset = () => {
    setTodoistToken('');
    setJsonText('');
    setFileName('');
    setError(null);
    setResult(null);
    if (fileInputRef.current) {
      fileInputRef.current.value = '';
    }
  };

  const tasksCreated = result?.tasks_created ?? result?.tasks_imported ?? 0;
  const tasksUpdated = result?.tasks_updated ?? 0;
  const projectsCreated = result?.projects_created ?? result?.projects_imported ?? 0;
  const projectsUpdated = result?.projects_updated ?? 0;

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      className="import-modal-dialog"
      contentStyle={{ maxWidth: 540 }}
    >
      <div className="modal-header">
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <UploadIcon size={20} color="var(--primary, #3e66dc)" />
            <h2 className="modal-title" style={{ margin: 0 }}>
              Import Tasks & Projects
            </h2>
          </div>
          <button
            className="header-icon-btn"
            style={{ color: 'var(--text-muted)' }}
            onClick={onClose}
            title="Close"
          >
            ✕
          </button>
        </div>

        <div style={{ fontSize: 13, color: 'var(--text-muted)', marginBottom: 16 }}>
          Import into workspace{' '}
          <strong>{workspaceMeta?.name || workspaceId || 'Default'}</strong>. Foreign remote IDs are indexed for zero-duplicate idempotent syncs.
        </div>

        {error && (
          <div
            style={{
              padding: '10px 14px',
              backgroundColor: 'rgba(239, 68, 68, 0.1)',
              border: '1px solid rgba(239, 68, 68, 0.3)',
              borderRadius: 6,
              color: '#dc2626',
              fontSize: 13,
              marginBottom: 16,
            }}
          >
            {error}
          </div>
        )}

        {result ? (
          <div
            style={{
              padding: '16px',
              backgroundColor: 'rgba(16, 185, 129, 0.1)',
              border: '1px solid rgba(16, 185, 129, 0.3)',
              borderRadius: 8,
              color: 'var(--text-main)',
              marginBottom: 20,
            }}
          >
            <div style={{ fontWeight: 600, color: '#059669', fontSize: 15, marginBottom: 8 }}>
              ✓ Import Completed Successfully!
            </div>
            <div style={{ fontSize: 13, display: 'flex', flexDirection: 'column', gap: 4 }}>
              <div>• Projects: <strong>{projectsCreated}</strong> created, <strong>{projectsUpdated}</strong> updated</div>
              <div>• Tasks: <strong>{tasksCreated}</strong> created, <strong>{tasksUpdated}</strong> updated</div>
              {result.errors && result.errors.length > 0 && (
                <div style={{ marginTop: 8, color: '#d97706', fontSize: 12 }}>
                  Warnings / Errors:
                  <ul style={{ margin: '4px 0 0 16px', padding: 0 }}>
                    {result.errors.map((w, idx) => (
                      <li key={idx}>{w}</li>
                    ))}
                  </ul>
                </div>
              )}
            </div>

            <div style={{ marginTop: 16, display: 'flex', gap: 10, justifyContent: 'flex-end' }}>
              <button
                type="button"
                className="btn btn-secondary"
                onClick={handleReset}
                style={{ padding: '6px 14px', fontSize: 13 }}
              >
                Import More
              </button>
              <button
                type="button"
                className="btn btn-primary"
                onClick={onClose}
                style={{ padding: '6px 16px', fontSize: 13 }}
              >
                Done
              </button>
            </div>
          </div>
        ) : (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            {/* Import Method Tabs */}
            <div
              style={{
                display: 'flex',
                borderBottom: '1px solid var(--border-subtle, #e5e5e5)',
                marginBottom: 4,
              }}
            >
              <button
                type="button"
                onClick={() => setImportMethod('token')}
                style={{
                  padding: '8px 14px',
                  background: 'none',
                  border: 'none',
                  borderBottom: importMethod === 'token' ? '2px solid var(--primary, #3e66dc)' : '2px solid transparent',
                  color: importMethod === 'token' ? 'var(--primary, #3e66dc)' : 'var(--text-muted)',
                  fontWeight: importMethod === 'token' ? 600 : 500,
                  fontSize: 13,
                  cursor: 'pointer',
                  display: 'flex',
                  alignItems: 'center',
                  gap: 6,
                }}
              >
                <KeyIcon size={14} />
                <span>Todoist API Token</span>
              </button>
              <button
                type="button"
                onClick={() => setImportMethod('file')}
                style={{
                  padding: '8px 14px',
                  background: 'none',
                  border: 'none',
                  borderBottom: importMethod === 'file' ? '2px solid var(--primary, #3e66dc)' : '2px solid transparent',
                  color: importMethod === 'file' ? 'var(--primary, #3e66dc)' : 'var(--text-muted)',
                  fontWeight: importMethod === 'file' ? 600 : 500,
                  fontSize: 13,
                  cursor: 'pointer',
                  display: 'flex',
                  alignItems: 'center',
                  gap: 6,
                }}
              >
                <UploadIcon size={14} />
                <span>File Upload / JSON</span>
              </button>
            </div>

            {importMethod === 'token' ? (
              <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
                <div>
                  <label
                    style={{
                      display: 'block',
                      fontSize: 13,
                      fontWeight: 600,
                      marginBottom: 6,
                      color: 'var(--text-main)',
                    }}
                  >
                    Todoist Personal API Token
                  </label>
                  <input
                    type="password"
                    value={todoistToken}
                    onChange={(e) => setTodoistToken(e.target.value)}
                    placeholder="e.g. 0123456789abcdef0123456789abcdef01234567"
                    autoComplete="off"
                    style={{
                      width: '100%',
                      padding: '8px 12px',
                      borderRadius: 6,
                      border: '1px solid var(--border-subtle, #ccc)',
                      backgroundColor: 'var(--bg-input, #fff)',
                      color: 'var(--text-main, #000)',
                      fontSize: 13,
                      boxSizing: 'border-box',
                    }}
                  />
                  <div style={{ fontSize: 12, color: 'var(--text-muted)', marginTop: 6, lineHeight: 1.5 }}>
                    Find your API token in Todoist: Open <strong>Settings</strong> → <strong>Integrations</strong> → <strong>Developer</strong> → copy the <strong>API token</strong>.
                  </div>
                </div>
              </div>
            ) : (
              <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
                {/* Format selection */}
                <div>
                  <label
                    style={{
                      display: 'block',
                      fontSize: 13,
                      fontWeight: 600,
                      marginBottom: 6,
                      color: 'var(--text-main)',
                    }}
                  >
                    File Format
                  </label>
                  <div style={{ display: 'flex', gap: 16 }}>
                    <label
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: 6,
                        fontSize: 13,
                        cursor: 'pointer',
                        color: 'var(--text-main)',
                      }}
                    >
                      <input
                        type="radio"
                        name="importFormat"
                        value="todoist"
                        checked={format === 'todoist'}
                        onChange={() => setFormat('todoist')}
                      />
                      Todoist Export (JSON)
                    </label>
                    <label
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: 6,
                        fontSize: 13,
                        cursor: 'pointer',
                        color: 'var(--text-main)',
                      }}
                    >
                      <input
                        type="radio"
                        name="importFormat"
                        value="json"
                        checked={format === 'json'}
                        onChange={() => setFormat('json')}
                      />
                      NotYetDone Workspace (JSON)
                    </label>
                  </div>
                </div>

                {/* File Chooser */}
                <div>
                  <label
                    style={{
                      display: 'block',
                      fontSize: 13,
                      fontWeight: 600,
                      marginBottom: 6,
                      color: 'var(--text-main)',
                    }}
                  >
                    Select File
                  </label>
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      gap: 10,
                    }}
                  >
                    <input
                      type="file"
                      ref={fileInputRef}
                      accept=".json,application/json,text/plain"
                      onChange={handleFileChange}
                      style={{ display: 'none' }}
                    />
                    <button
                      type="button"
                      className="btn btn-secondary"
                      onClick={() => fileInputRef.current?.click()}
                      style={{ padding: '6px 14px', fontSize: 13 }}
                    >
                      Choose File...
                    </button>
                    <span
                      style={{
                        fontSize: 13,
                        color: fileName ? 'var(--text-main)' : 'var(--text-muted)',
                        fontStyle: fileName ? 'normal' : 'italic',
                      }}
                    >
                      {fileName || 'No file selected (or paste JSON below)'}
                    </span>
                  </div>
                </div>

                {/* Paste JSON */}
                <div>
                  <label
                    style={{
                      display: 'block',
                      fontSize: 13,
                      fontWeight: 600,
                      marginBottom: 6,
                      color: 'var(--text-main)',
                    }}
                  >
                    Or Paste JSON
                  </label>
                  <textarea
                    value={jsonText}
                    onChange={(e) => setJsonText(e.target.value)}
                    placeholder='{"projects": [...], "items": [...]}'
                    rows={6}
                    style={{
                      width: '100%',
                      fontFamily: 'monospace',
                      fontSize: 12,
                      padding: 10,
                      borderRadius: 6,
                      border: '1px solid var(--border-subtle, #ccc)',
                      backgroundColor: 'var(--bg-input, #fff)',
                      color: 'var(--text-main, #000)',
                      resize: 'vertical',
                      boxSizing: 'border-box',
                    }}
                  />
                </div>
              </div>
            )}

            {/* Modal Actions */}
            <div
              style={{
                display: 'flex',
                justifyContent: 'flex-end',
                gap: 10,
                marginTop: 8,
              }}
            >
              <button
                type="button"
                className="btn btn-secondary"
                onClick={onClose}
                disabled={isUploading}
                style={{ padding: '8px 16px', fontSize: 13 }}
              >
                Cancel
              </button>
              <button
                type="button"
                className="btn btn-primary"
                onClick={handleImport}
                disabled={isUploading || (importMethod === 'token' ? !todoistToken.trim() : !jsonText.trim())}
                style={{
                  padding: '8px 18px',
                  fontSize: 13,
                  display: 'flex',
                  alignItems: 'center',
                  gap: 8,
                }}
              >
                {isUploading && (
                  <span
                    className="spinner"
                    style={{
                      width: 14,
                      height: 14,
                      border: '2px solid rgba(255,255,255,0.4)',
                      borderTopColor: '#ffffff',
                      borderRadius: '50%',
                      display: 'inline-block',
                      animation: 'spin 0.8s linear infinite',
                    }}
                  />
                )}
                <span>
                  {isUploading
                    ? (importMethod === 'token' ? 'Fetching from Todoist...' : 'Importing...')
                    : (importMethod === 'token' ? 'Import from Todoist' : 'Import')}
                </span>
              </button>
            </div>
          </div>
        )}
    </Modal>
  );
}
