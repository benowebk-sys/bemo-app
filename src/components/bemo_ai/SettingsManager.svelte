<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import {
    getOutputDir,
    getCookiesFile,
    getBrowserCookies,
    loadSettings,
    saveSettings,
  } from '$lib/stores/bemo_ai_settings_store.svelte';
  import {
    detectBrowsers,
    extractBrowserCookies,
    signInOpen,
    signInRemove,
    signInStatus,
    type DetectedBrowser,
    type SignInStatus,
  } from '$lib/api/bemo_ai';
  import { showToast } from '$lib/stores/toast-store.svelte';
  import { onMount } from 'svelte';
  import { t } from '$lib/i18n';

  let outputDir = $state('');
  let cookiesFile = $state('');
  let browserCookies = $state('auto');
  let detectedBrowsers = $state<DetectedBrowser[]>([]);
  let saving = $state(false);
  let testingBridge = $state(false);
  let signIns = $state<Record<string, SignInStatus>>({});
  const signInSites = [
    { platform: 'instagram', name: 'Instagram' },
    { platform: 'facebook', name: 'Facebook' },
  ];
  const pollingSignIns = new Set<string>();

  let isDirty = $derived(
    outputDir.trim() !== getOutputDir().trim() ||
    cookiesFile.trim() !== getCookiesFile().trim() ||
    browserCookies.trim() !== getBrowserCookies().trim()
  );

  onMount(async () => {
    await loadSettings();
    outputDir = getOutputDir();
    cookiesFile = getCookiesFile();
    browserCookies = getBrowserCookies();

    try {
      detectedBrowsers = await detectBrowsers();
    } catch (err) {
      console.warn('Failed to detect browsers:', err);
    }

    for (const site of signInSites) {
      await refreshSignIn(site.platform);
    }
  });

  async function refreshSignIn(platform: string) {
    try {
      signIns = { ...signIns, [platform]: await signInStatus(platform) };
    } catch (err) {
      console.warn('Failed to read sign-in status:', err);
    }
  }

  // Keeps checking while the sign-in window is open, then stops on its own.
  async function watchSignIn(platform: string) {
    if (pollingSignIns.has(platform)) return;
    pollingSignIns.add(platform);
    try {
      for (let i = 0; i < 450; i++) {
        await new Promise((resolve) => setTimeout(resolve, 2000));
        await refreshSignIn(platform);
        if (!signIns[platform]?.waiting) break;
      }
    } finally {
      pollingSignIns.delete(platform);
    }
  }

  async function handleSignIn(platform: string, name: string) {
    try {
      await signInOpen(platform);
      await refreshSignIn(platform);
      void watchSignIn(platform);
    } catch (err: unknown) {
      const msg = typeof err === 'string' ? err : err instanceof Error ? err.message : `Could not open the ${name} sign-in`;
      showToast('error', msg);
    }
  }

  async function handleSignOut(platform: string, name: string) {
    try {
      await signInRemove(platform);
      await refreshSignIn(platform);
      showToast('success', `Saved ${name} sign-in removed`);
    } catch (err: unknown) {
      const msg = typeof err === 'string' ? err : err instanceof Error ? err.message : `Could not remove the ${name} sign-in`;
      showToast('error', msg);
    }
  }

  async function browseOutputDir() {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: 'Select Bemo AI Output Directory',
      });
      if (selected && typeof selected === 'string') {
        outputDir = selected;
      }
    } catch (err) {
      console.error('Failed to open directory dialog:', err);
    }
  }

  async function browseCookiesFile() {
    try {
      const selected = await open({
        directory: false,
        multiple: false,
        title: 'Select Netscape Cookies File',
        filters: [
          { name: 'Netscape Cookies (*.txt, *.cookies)', extensions: ['txt', 'cookies'] },
          { name: 'All Files (*.*)', extensions: ['*'] },
        ],
      });
      if (selected && typeof selected === 'string') {
        cookiesFile = selected;
      }
    } catch (err) {
      console.error('Failed to open file dialog:', err);
    }
  }

  function clearCookies() {
    cookiesFile = '';
  }

  async function handleTestBridge() {
    testingBridge = true;
    try {
      const result = await extractBrowserCookies(browserCookies, 'instagram');
      showToast('success', result || 'Browser bridge connected successfully');
    } catch (err: unknown) {
      const msg = typeof err === 'string' ? err : err instanceof Error ? err.message : 'Bridge test failed';
      showToast('error', msg);
    } finally {
      testingBridge = false;
    }
  }

  async function handleSave() {
    saving = true;
    try {
      await saveSettings(outputDir, cookiesFile, browserCookies);
      outputDir = getOutputDir();
      cookiesFile = getCookiesFile();
      browserCookies = getBrowserCookies();
      showToast('success', 'Bemo AI settings saved successfully');
    } catch (error) {
      console.error('Failed to save settings:', error);
      showToast('error', 'Failed to save settings');
    } finally {
      saving = false;
    }
  }
</script>

<div class="sm-page">
  <div class="section-header">
    <span class="section-header-title">STORAGE & DESTINATION</span>
  </div>

  <div class="surface-card sm-group">
    <div class="sm-row">
      <div class="sm-label-col">
        <span class="sm-title">Output Directory</span>
        <span class="sm-desc">Destination directory for all saved media and archives.</span>
      </div>
      <div class="sm-action-col">
        <span class="sm-path-text" title={outputDir || 'Not configured'}>
          {outputDir || 'Not configured'}
        </span>
        <button type="button" class="btn btn-secondary" onclick={browseOutputDir}>
          Browse...
        </button>
      </div>
    </div>
  </div>

  <div class="section-header" style="margin-top: var(--space-4);">
    <span class="section-header-title">INSTAGRAM AND FACEBOOK SIGN-IN</span>
  </div>

  <div class="surface-card sm-group">
    {#each signInSites as site (site.platform)}
      {@const status = signIns[site.platform]}
      <div class="sm-row">
        <div class="sm-label-col">
          <span class="sm-title">{site.name} sign-in</span>
          <span class="sm-desc">
            {#if status?.waiting}
              Finish signing in to {site.name} in the window that opened. It closes by itself when done.
            {:else if status?.signed_in}
              Signed in. Private posts and videos on {site.name} can be listed and downloaded.
            {:else}
              Sign in once inside Bemo to list private posts and videos. Chrome and Edge logins cannot be read from outside.
            {/if}
          </span>
        </div>
        <div class="sm-action-col">
          {#if status?.signed_in && !status?.waiting}
            <button type="button" class="btn btn-ghost" onclick={() => handleSignOut(site.platform, site.name)}>
              Remove sign-in
            </button>
          {/if}
          <button
            type="button"
            class="btn btn-secondary"
            onclick={() => handleSignIn(site.platform, site.name)}
            disabled={status?.waiting}
          >
            {status?.signed_in ? 'Sign in again' : `Sign in to ${site.name}`}
          </button>
        </div>
      </div>
    {/each}
  </div>

  <div class="section-header" style="margin-top: var(--space-4);">
    <span class="section-header-title">AUTOMATIC BROWSER COOKIE BRIDGE</span>
  </div>

  <div class="surface-card sm-group">
    <div class="sm-row">
      <div class="sm-label-col">
        <span class="sm-title">Browser Session Bridge</span>
        <span class="sm-desc">Automatically reads session credentials to download private posts, stories, and highlights without manual file exports.</span>
      </div>
      <div class="sm-action-col">
        <select bind:value={browserCookies} class="sm-select">
          <option value="auto">System Default (Automatic)</option>
          {#each detectedBrowsers as browser (browser.id)}
            <option value={browser.id}>
              {browser.name} {browser.is_default ? '(Default)' : ''}
            </option>
          {/each}
          <option value="none">Disabled (No Browser Cookies)</option>
        </select>

        <button
          type="button"
          class="btn btn-secondary"
          onclick={handleTestBridge}
          disabled={testingBridge || browserCookies === 'none'}
          title="Verify session cookies can be reached"
        >
          {testingBridge ? 'Testing...' : 'Test Bridge'}
        </button>
      </div>
    </div>

    <div class="sm-row">
      <div class="sm-label-col">
        <span class="sm-title">Manual Cookie Jar (Optional)</span>
        <span class="sm-desc">Use a Netscape cookies.txt file instead of the automatic browser bridge.</span>
      </div>
      <div class="sm-action-col">
        {#if cookiesFile}
          <span class="sm-path-text" title={cookiesFile}>{cookiesFile}</span>
          <button type="button" class="btn btn-ghost" onclick={clearCookies}>Clear</button>
        {/if}
        <button type="button" class="btn btn-secondary" onclick={browseCookiesFile}>
          {cookiesFile ? 'Change...' : 'Select File...'}
        </button>
      </div>
    </div>
  </div>

  <!-- Save Button -->
  <div class="sm-save-row">
    <button
      type="button"
      class="btn btn-lg btn-primary"
      onclick={handleSave}
      disabled={saving || !isDirty}
    >
      {saving ? 'Saving...' : 'Save Settings'}
    </button>
  </div>
</div>

<style>
  .sm-page {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    width: 100%;
  }

  .sm-group {
    display: flex;
    flex-direction: column;
  }

  .sm-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding: var(--space-4);
    border-bottom: var(--hairline) solid var(--separator);
  }

  .sm-row:last-child {
    border-bottom: none;
  }

  .sm-label-col {
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
    min-width: 0;
  }

  .sm-title {
    font-size: var(--text-base);
    font-weight: 500;
    color: var(--text);
  }

  .sm-desc {
    font-size: var(--text-sm);
    color: var(--text-dim);
    line-height: 1.4;
  }

  .sm-action-col {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-shrink: 0;
  }

  .sm-path-text {
    max-width: 200px;
    font-size: var(--text-sm);
    color: var(--text-muted);
    font-family: var(--font-mono);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sm-select {
    min-width: 190px;
  }

  .sm-save-row {
    display: flex;
    justify-content: flex-end;
    margin-top: var(--space-4);
  }
</style>
