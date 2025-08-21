import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

function WidgetBrowser({ onWidgetInstalled }) {
  const [packages, setPackages] = useState([]);
  const [filteredPackages, setFilteredPackages] = useState([]);
  const [searchQuery, setSearchQuery] = useState('');
  const [selectedTags, setSelectedTags] = useState([]);
  const [availableTags, setAvailableTags] = useState([]);
  const [loading, setLoading] = useState(true);
  const [installing, setInstalling] = useState(null);

  useEffect(() => {
    loadPackages();
  }, []);

  useEffect(() => {
    // Extract unique tags from all packages
    const tags = new Set();
    packages.forEach(pkg => {
      pkg.tags.forEach(tag => tags.add(tag));
    });
    setAvailableTags(Array.from(tags).sort());

    // Filter packages based on search and tags
    let filtered = packages;
    if (searchQuery) {
      filtered = filtered.filter(pkg =>
        pkg.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
        pkg.description.toLowerCase().includes(searchQuery.toLowerCase()) ||
        pkg.author.toLowerCase().includes(searchQuery.toLowerCase())
      );
    }
    if (selectedTags.length > 0) {
      filtered = filtered.filter(pkg =>
        selectedTags.some(tag => pkg.tags.includes(tag))
      );
    }
    setFilteredPackages(filtered);
  }, [packages, searchQuery, selectedTags]);

  const loadPackages = async () => {
    try {
      const loadedPackages = await invoke('load_widget_packages');
      setPackages(loadedPackages);
    } catch (error) {
      console.error('Failed to load packages:', error);
    } finally {
      setLoading(false);
    }
  };

  const handleInstall = async (packageData) => {
    setInstalling(packageData.name);
    try {
      const widgetId = await invoke('download_and_install_widget', { package: packageData });
      if (onWidgetInstalled) {
        onWidgetInstalled(widgetId);
      }
      // Reload packages to update installation status
      await loadPackages();
    } catch (error) {
      console.error('Failed to install widget:', error);
      alert(`Failed to install widget: ${error}`);
    } finally {
      setInstalling(null);
    }
  };

  const toggleTag = (tag) => {
    setSelectedTags(prev =>
      prev.includes(tag)
        ? prev.filter(t => t !== tag)
        : [...prev, tag]
    );
  };

  const addRepository = async () => {
    const repoUrl = prompt('Enter GitHub repository URL:');
    if (!repoUrl) return;

    try {
      const metadata = await invoke('fetch_widget_package_metadata', { repoUrl });

      // Construct script URL (assuming main branch)
      const scriptUrl = repoUrl
        .replace('github.com', 'raw.githubusercontent.com')
        .replace('/tree/', '/') + '/main/script.js';

      // Construct icon URL (optional)
      let iconUrl = null;
      try {
        const iconTestUrl = repoUrl
          .replace('github.com', 'raw.githubusercontent.com')
          .replace('/tree/', '/') + '/main/icon.png';
        const iconResponse = await fetch(iconTestUrl);
        if (iconResponse.ok) {
          iconUrl = iconTestUrl;
        }
      } catch (e) {
        // Icon doesn't exist, continue without it
      }

      const newPackage = {
        id: null,
        name: metadata.name,
        description: metadata.description,
        version: metadata.version,
        author: metadata.author,
        repository_url: repoUrl,
        script_url: scriptUrl,
        icon_url: iconUrl,
        permissions: metadata.permissions,
        tags: metadata.tags,
        installed: false,
        installed_version: null,
      };

      await invoke('save_widget_package', { package: newPackage });
      await loadPackages();
    } catch (error) {
      console.error('Failed to add repository:', error);
      alert(`Failed to add repository: ${error}`);
    }
  };

  if (loading) {
    return <div className="widget-browser-loading">Loading widget packages...</div>;
  }

  return (
    <div className="widget-browser">
      <div className="widget-browser-header">
        <h2>Widget Browser</h2>
        <button onClick={addRepository} className="add-repo-btn">
          Add Repository
        </button>
      </div>

      <div className="widget-browser-filters">
        <input
          type="text"
          placeholder="Search widgets..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          className="search-input"
        />

        <div className="tags-filter">
          <h4>Filter by tags:</h4>
          <div className="tags-container">
            {availableTags.map(tag => (
              <button
                key={tag}
                className={`tag-btn ${selectedTags.includes(tag) ? 'active' : ''}`}
                onClick={() => toggleTag(tag)}
              >
                {tag}
              </button>
            ))}
          </div>
        </div>
      </div>

      <div className="widget-packages-grid">
        {filteredPackages.length === 0 ? (
          <div className="no-packages">
            {packages.length === 0
              ? 'No widget packages available. Add a repository to get started!'
              : 'No packages match your search criteria.'}
          </div>
        ) : (
          filteredPackages.map(pkg => (
            <div key={pkg.name} className="widget-package-card">
              <div className="package-header">
                <h3>{pkg.name}</h3>
                <span className="package-version">v{pkg.version}</span>
              </div>

              <p className="package-description">{pkg.description}</p>
              <p className="package-author">By {pkg.author}</p>

              <div className="package-tags">
                {pkg.tags.map(tag => (
                  <span key={tag} className="package-tag">{tag}</span>
                ))}
              </div>

              <div className="package-permissions">
                <h5>Permissions:</h5>
                <ul>
                  {pkg.permissions.allow_http && <li>🌐 HTTP Requests</li>}
                  {pkg.permissions.allow_filesystem && <li>💾 File System Access</li>}
                  {pkg.permissions.allow_network && <li>📡 Network Access</li>}
                  {!pkg.permissions.allow_http && !pkg.permissions.allow_filesystem && !pkg.permissions.allow_network && (
                    <li>✅ Sandboxed (Secure)</li>
                  )}
                </ul>
              </div>

              <div className="package-actions">
                {pkg.installed ? (
                  <div className="installed-status">
                    ✅ Installed (v{pkg.installed_version})
                  </div>
                ) : (
                  <button
                    onClick={() => handleInstall(pkg)}
                    disabled={installing === pkg.name}
                    className="install-btn"
                  >
                    {installing === pkg.name ? 'Installing...' : 'Install'}
                  </button>
                )}
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
}

export default WidgetBrowser;