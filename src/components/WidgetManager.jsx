import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

const WidgetManager = ({ onWidgetCreated, onWidgetDeleted }) => {
  const [isOpen, setIsOpen] = useState(false);
  const [widgetForm, setWidgetForm] = useState({
    title: '',
    script: '',
    permissions: {
      allow_http: false,
      allow_filesystem: false,
      allow_network: false
    }
  });

  const handleCreateWidget = async () => {
    try {
      const widgetId = await invoke('create_widget', {
        title: widgetForm.title,
        script: widgetForm.script,
        permissions: widgetForm.permissions
      });

      onWidgetCreated(widgetId);
      setWidgetForm({
        title: '',
        script: '',
        permissions: {
          allow_http: false,
          allow_filesystem: false,
          allow_network: false
        }
      });
      setIsOpen(false);
    } catch (error) {
      console.error('Failed to create widget:', error);
    }
  };

  const handleDeleteWidget = async (widgetId) => {
    try {
      await invoke('delete_widget', { widgetId });
      onWidgetDeleted(widgetId);
    } catch (error) {
      console.error('Failed to delete widget:', error);
    }
  };

  const presetWidgets = [
    {
      title: 'Clock',
      script: `widget.setText(new Date().toLocaleTimeString());
widget.on("timer", 1000, () => {
  widget.setText(new Date().toLocaleTimeString());
});`
    },
    {
      title: 'CPU Monitor',
      script: `widget.setText('CPU: Loading...');
setInterval(() => {
  const cpu = widget.getCPUUsage();
  widget.setText('CPU: ' + cpu.toFixed(1) + '%');
}, 2000);`
    },
    {
      title: 'Memory Monitor',
      script: `widget.setText('Memory: Loading...');
setInterval(() => {
  const memory = widget.getMemoryUsage();
  widget.setText('Memory: ' + memory.toFixed(1) + '%');
}, 2000);`
    },
    {
      title: 'RSS Reader',
      script: `widget.setText('Loading RSS...');
widget.readRSS('https://feeds.npr.org/1001/rss.xml').then(feed => {
  widget.setText(feed.title + '\\n' + feed.items[0].title);
}).catch(err => {
  widget.setText('RSS Error: ' + err);
});`,
      permissions: { allow_network: true }
    }
  ];

  const loadPreset = (preset) => {
    setWidgetForm({
      title: preset.title,
      script: preset.script,
      permissions: preset.permissions || {
        allow_http: false,
        allow_filesystem: false,
        allow_network: false
      }
    });
  };

  return (
    <>
      <button
        onClick={() => setIsOpen(true)}
        style={{
          position: 'fixed',
          top: '20px',
          right: '20px',
          padding: '10px 15px',
          backgroundColor: '#007bff',
          color: 'white',
          border: 'none',
          borderRadius: '5px',
          cursor: 'pointer',
          zIndex: 10000
        }}
      >
        Manage Widgets
      </button>

      {isOpen && (
        <div style={{
          position: 'fixed',
          top: 0,
          left: 0,
          right: 0,
          bottom: 0,
          backgroundColor: 'rgba(0,0,0,0.5)',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          zIndex: 10001
        }}>
          <div style={{
            backgroundColor: 'white',
            padding: '20px',
            borderRadius: '8px',
            maxWidth: '600px',
            width: '90%',
            maxHeight: '80vh',
            overflow: 'auto'
          }}>
            <h2>Widget Manager</h2>

            <div style={{ marginBottom: '20px' }}>
              <h3>Quick Presets</h3>
              <div style={{ display: 'flex', gap: '10px', flexWrap: 'wrap' }}>
                {presetWidgets.map((preset, index) => (
                  <button
                    key={index}
                    onClick={() => loadPreset(preset)}
                    style={{
                      padding: '8px 12px',
                      backgroundColor: '#f8f9fa',
                      border: '1px solid #ddd',
                      borderRadius: '4px',
                      cursor: 'pointer'
                    }}
                  >
                    {preset.title}
                  </button>
                ))}
              </div>
            </div>

            <div style={{ marginBottom: '20px' }}>
              <h3>Create New Widget</h3>
              <div style={{ marginBottom: '10px' }}>
                <input
                  type="text"
                  placeholder="Widget Title"
                  value={widgetForm.title}
                  onChange={(e) => setWidgetForm({...widgetForm, title: e.target.value})}
                  style={{
                    width: '100%',
                    padding: '8px',
                    marginBottom: '10px',
                    border: '1px solid #ddd',
                    borderRadius: '4px'
                  }}
                />
                <textarea
                  placeholder="JavaScript Code"
                  value={widgetForm.script}
                  onChange={(e) => setWidgetForm({...widgetForm, script: e.target.value})}
                  style={{
                    width: '100%',
                    height: '150px',
                    padding: '8px',
                    border: '1px solid #ddd',
                    borderRadius: '4px',
                    fontFamily: 'monospace'
                  }}
                />
              </div>

              <div style={{ marginBottom: '20px' }}>
                <h4>Permissions</h4>
                <label style={{ display: 'block', marginBottom: '5px' }}>
                  <input
                    type="checkbox"
                    checked={widgetForm.permissions.allow_http}
                    onChange={(e) => setWidgetForm({
                      ...widgetForm,
                      permissions: {...widgetForm.permissions, allow_http: e.target.checked}
                    })}
                  />
                  Allow HTTP Requests
                </label>
                <label style={{ display: 'block', marginBottom: '5px' }}>
                  <input
                    type="checkbox"
                    checked={widgetForm.permissions.allow_filesystem}
                    onChange={(e) => setWidgetForm({
                      ...widgetForm,
                      permissions: {...widgetForm.permissions, allow_filesystem: e.target.checked}
                    })}
                  />
                  Allow Filesystem Access
                </label>
                <label style={{ display: 'block' }}>
                  <input
                    type="checkbox"
                    checked={widgetForm.permissions.allow_network}
                    onChange={(e) => setWidgetForm({
                      ...widgetForm,
                      permissions: {...widgetForm.permissions, allow_network: e.target.checked}
                    })}
                  />
                  Allow Network Access
                </label>
              </div>
            </div>

            <div style={{ display: 'flex', gap: '10px', justifyContent: 'flex-end' }}>
              <button
                onClick={() => setIsOpen(false)}
                style={{
                  padding: '10px 20px',
                  backgroundColor: '#6c757d',
                  color: 'white',
                  border: 'none',
                  borderRadius: '4px',
                  cursor: 'pointer'
                }}
              >
                Cancel
              </button>
              <button
                onClick={handleCreateWidget}
                style={{
                  padding: '10px 20px',
                  backgroundColor: '#28a745',
                  color: 'white',
                  border: 'none',
                  borderRadius: '4px',
                  cursor: 'pointer'
                }}
              >
                Create Widget
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
};

export default WidgetManager;