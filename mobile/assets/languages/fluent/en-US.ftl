app-title = Dure
app-title-full = Dure Installer
app-description = Distributed e-commerce platform for small shop owners.
settings = Settings
exit = Exit
debloat = Debloat
scan = Scan
apps = Apps
usage = Usage
devices = Devices:
users = Users:
select-device = Select device
all-users = All Users
refresh = Refresh
logs = Application Logs:
theme-mode = Theme Mode:
lightdark-mode = Light/Dark Mode:
contrast-level = Contrast Level:
log-level = Log Level:
ok = OK
stop = Stop
sort-by = Sort:

# Apps Tab
app-list = App List:
select-app-list = Select an app list
apps-found = ({ $count } apps)
category = Category
app-name = App Name
links = Links
install = Install
installed = Installed
uninstall = Uninstall
enable = Enable
disable = Disable
app-list-info = App List Info
package-info = Package Info
refresh-list = Refresh List
install-success = Installation Successful
uninstall-success = Uninstallation Successful
uninstall-confirm-title = Confirm Uninstall
uninstall-confirm-single = Uninstalling "{ $name }" will delete the app and its data. This action cannot be undone.
uninstall-confirm-batch = Uninstalling { $count } selected apps will delete them and their data. This action cannot be undone.
install-error = Installation Error
check-update = Check for Update
update-now = Update Now
checking-update = Checking...
update-available = Update available:
up-to-date = Up to date
update-error = Update check failed
autoupdate = Auto Update
autoupdate-desc = Automatically check for updates on startup
update-available-title = Update Available
update-available-message = A new version is available:
release-notes = Release Notes:
update-android-instruction = Click "Update Now" to open the download page in your browser. After downloading, install the APK to update the app.
update-desktop-instruction = Click "Update Now" to download and install the update automatically.

# Debloat Tab
all = All ({ $enabled }/{ $total })
recommended = Recommended ({ $enabled }/{ $total })
advanced = Advanced ({ $enabled }/{ $total })
expert = Expert ({ $enabled }/{ $total })
unsafe = Unsafe ({ $enabled }/{ $total })
unknown = Unknown ({ $enabled }/{ $total })
label-recommended = Recommended
label-advanced = Advanced
label-expert = Expert
label-unsafe = Unsafe
label-unknown = Unknown
show-only-enabled = Show only enabled
hide-system-app = Hide system app
filter = Filter:
filter-hint = Search packages...
show-only-installable = Show only installable
disable-github-install = Disable GitHub installation
col-package-name = Package Name
col-debloat-category = Debloat Category
col-runtime-permissions = Runtime Permissions
col-enabled = Enabled
col-stalkerware = Stalkerware
col-install-reason = Install Reason
col-tasks = Tasks
stalkerware = STALKERWARE
not-listed = NOT LISTED
stalkerware-info = This package is identified as stalkerware
no-packages-loaded = No packages loaded. Please select a device from the dropdown.
deselect-all = Deselect All
selected-count = Selected: { $count }
uninstall-selected = Uninstall Selected ({ $count })
disable-selected = Disable Selected ({ $count })
enable-selected = Enable Selected ({ $count })

# Scan Tab
virustotal-filter = VirusTotal Filter:
scanning-packages = Scanning packages...
malicious = Malicious ({ $enabled }/{ $total })
malicious-ignored = Malicious-Ignored ({ $enabled }/{ $total })
suspicious = Suspicious ({ $enabled }/{ $total })
safe = Safe ({ $enabled }/{ $total })
no-specific-threat = No Specific Threat ({ $enabled }/{ $total })
not-scanned = Not Scanned ({ $enabled }/{ $total })
hybrid-analysis-filter = Hybrid-Analysis Filter:
col-izzy-risk = IzzyRisk
col-virustotal = VirusTotal
col-hybrid-analysis = HybridAnalysis
scan-not-initialized = Not initialized
scan-not-scanned = Not scanned
scan-scanning = Scanning... ({ $scanned }/{ $total })
scan-error = Error
scan-error-msg = Error: { $message }
scan-skip = skip
scan-404 = 404
scan-malicious = malicious { $count }/{ $total }
scan-suspicious = suspicious { $count }/{ $total }
scan-clean = clean { $count }/{ $total }
scan-no-results = No results
ha-malicious = malicious
ha-malicious-score = malicious ({ $score })
ha-malicious-tags = malicious ({ $tags })
ha-suspicious = suspicious
ha-suspicious-score = suspicious ({ $score })
ha-suspicious-tags = suspicious ({ $tags })
ha-whitelisted = whitelisted
ha-whitelisted-score = whitelisted ({ $score })
ha-whitelisted-tags = whitelisted ({ $tags })
ha-no-result = no-result
ha-no-specific-threat = no specific threat
ha-no-specific-threat-score = no specific threat ({ $score })
ha-no-specific-threat-tags = no specific threat ({ $tags })
ha-skipped = skip
ha-rate-limited = rate limited
ha-submitted = submitted
ha-pending = pending ({ $jobid }...)
ha-pending-analysis = pending analysis
ha-analysis-error = analysis error
ha-upload-error = upload error
ha-404 = 404 Not Found
ha-file-too-large = File too large: { $size }
ha-file-too-large-default = File too large (>100 MB)
ha-pull-failed = Pull failed: File not found
ha-temp-dir-error = Temp dir error
ha-wait-hours = { $text } (wait { $hours }h{ $mins }m)
ha-wait-mins = { $text } (wait { $mins }m)
ha-wait-less-than-min = { $text } (wait <1m)
refresh-scan = Re-scan this package
izzyrisk-calculation = IzzyRisk Calculation:
calculating-risk-scores = Calculating risk scores...

# Usage Tab
usage-control = Usage Control
no-usage-stats = No usage statistics available. Select a device to view usage stats.
usage-statistics = Usage Statistics:

# Settings
display-size = Display Size:
color-mode = Color Mode:
light-mode = ☀️ Light
auto-mode = 🌗 Auto
dark-mode = 🌙 Dark
contrast = Contrast:
contrast-high = High
contrast-medium = Medium
contrast-normal = Normal
allow-unsafe-app-remove = Allow unsafe app uninstall/disable
virustotal-api-key = VirusTotal(4/min) API Key:
get-api-key = Get API Key
allow-virustotal-upload = Allow VirusTotal file upload
virustotal-upload-desc = (Upload files not found in VirusTotal for analysis)
hybridanalysis-api-key = HybridAnalysis(200/min) API Key:
allow-hybridanalysis-upload = Allow Hybrid Analysis file upload
hybridanalysis-upload-desc = (Upload files not found in Hybrid Analysis for scanning)
hybridanalysis-tag-ignorelist = HybridAnalysis Tag Ignorelist:
google-play-renderer = Google Play Renderer
google-play-renderer-desc = (Fetch and display app info from Google Play Store)
fdroid-renderer = F-Droid Renderer
fdroid-renderer-desc = (Fetch and display app info from F-Droid for non-system apps)
apkmirror-renderer = APKMirror Renderer
apkmirror-renderer-desc = (Fetch and display app info from APKMirror)
rendering-google-play = Google Play
rendering-fdroid = F-Droid
rendering-apkmirror = APKMirror
apkmirror-email = APKMirror Email:
email-hint = your@email.com
apkmirror-name = APKMirror Name:
name-hint = Your Name (optional)
apkmirror-auto-upload = APKMirror Auto-Upload
apkmirror-auto-upload-desc = (Auto-upload APKs when device version is newer than APKMirror)
invalidate-cache = 404 Invalidate Cache
invalidate-cache-desc = (Clear cached apps and scan results)
show-logs = Show Logs:
show = Show
cancel = Cancel
save = Save
flush = Flush

# Status & Errors
status-checking-api = Checking API
status-pulling-file = Pulling file
status-uploading = Uploading
error-invalid-package-id = Invalid package ID (less than 2 domain levels)
error-timeout-rate-limit = Timeout waiting for rate limit
error-email-not-configured = Email not configured
error-rate-limit-reached = Rate limit reached (429)
error-app-not-found = App not found

# GUI Descriptions
debloat-description = Debloat android applications with Universal Android Debloater list:
loading-packages = Loading package details...
batch-uninstall = Batch Uninstall
uninstalling-packages = Uninstalling packages...
batch-disable = Batch Disable
disabling-packages = Disabling packages...
batch-enable = Batch Enable
enabling-packages = Enabling packages...
scan-description = Scan viruses with virustotal and hybridanalysis:
set-api-keys = Please set virustotal or hybridanalysis apikey in settings.
apps-description = Lists of Foss applications :
usage-description = Application Usage :
language = Language:
font = Font:
text-style = Text Style:

# Disclaimer Dialog
disclaimer-title = ⚠ Warning
disclaimer-no-user-data = • This app does not operate over user files or any user data.
disclaimer-uninstall-warning = • Uninstall action will delete app with userdata for the app. Make careful to uninstall app.

close = Close

# About Dialog
about = About
about-description = Mycart & Prosody installer and manager for small shop owners. Automate GCP deployment, DNS configuration, SSH management, and security hardening for your e-commerce backend.
about-version = Version
about-website = Website
about-credits = Credits
about-reference-projects = Reference Projects
about-rust-libraries = Rust Libraries

# Clipboard
clipboard-copy = Copy
clipboard-paste = Paste

# Tray Menu (Desktop)
tray-show-app = Show App
tray-cache-dir = Open Cache Directory
tray-refresh-stores = Refresh Store Listings
tray-view-orders = View Recent Orders
tray-quit = Quit

# Main UI (dure.rs)
status-fetching-all = Fetching store listings and product data...
status-fetching-products = Fetching products...
status-downloading-history = Downloading order history...
status-loading-page = Loading more products (page { $page })...
status-loading-details = Loading product details...
product-title-label = Product: { $title }
product-price-label = Price: { $price }
button-add-to-cart = Add to Cart
button-buy-now = Buy Now
button-more-info = More Info
dialog-loading-products = Loading Products
status-filter = Product Filter
status-all = All
status-favorites = Favorites
status-on-sale = On Sale
status-new-arrivals = New Arrivals
switch-favorite = Favorite
switch-blacklist = Blacklist

# Navigation Tabs (dure.rs)
tab-platform = Platform
tab-seller-info = Seller Info
tab-server = Server
tab-ssh = SSH
tab-domain = Domain
tab-site = Site
tab-mycart = Mycart
tab-roles = Roles
tab-members = Members
tab-channel = Channel
tab-dm = DM
tab-products = Products
tab-orders = Orders
tab-email = Email
tab-client = Client

# Profile Selector
profile = Profile:
none = None
create-profile = + Create New Profile
delete-profile = Delete Profile
close-profile = Close Profile

# Profile Login Dialog
profile-login-title = Login Profile
profile-login-heading = Enter Profile Password
password = Password:
password-hint = Enter password

# Profile Create Dialog
profile-create-title = Create New Profile
profile-create-heading = Create a New Profile
profile-name = Profile Name:
profile-name-hint = Enter profile name (a-z, A-Z, 0-9, -, _)
password-confirm = Confirm Password:
password-confirm-hint = Confirm password
create = Create

# Delete Platform Dialog
delete-platform-title = Delete Platform
delete-platform-heading = Confirm Platform Deletion
delete = Delete
remove = Remove

# Add Platform Dialog
add-platform-title = Add Platform
add-platform-heading = Add Cloud Platform
add = Add

# DNS Wizard Dialog
dns-wizard-redirect-message = You will be redirected to Cloudflare to authorize access.
dns-wizard-account-connected = Account connected
dns-wizard-account-id-required = Warning: Account ID required to continue
dns-wizard-restart-verification = Restart Verification
dns-wizard-restarting-verification = Restarting OAuth verification...
dns-wizard-oauth-tooltip = Opens browser for OAuth authentication
dns-wizard-step2-title = Step 2: Domain Selection
dns-wizard-step2-have-domain = I have domain
dns-wizard-step2-label-domain = Domain:
dns-wizard-button-add = Add
dns-wizard-step2-register-domain = I want to register domain
dns-wizard-button-search = Search
dns-wizard-opened-dashboard = Opened Cloudflare dashboard
dns-wizard-select-domain = Select domain to use:
dns-wizard-no-domains = No domains found. Click Refresh to load domains.
dns-wizard-step3-title = Step 3: VM Selection
dns-wizard-step3-select-vm = Select VM to bind with DNS:
dns-wizard-step3-no-platforms = No platforms available. Please add a platform in Platform tab first.
dns-wizard-step4-title = Step 4: DNS Setup
dns-wizard-step4-status = Status of DNS settings:
dns-wizard-button-setup-dns = Setup DNS
dns-wizard-step4-overwrite-warning = setup dns will overwrite to next values for your domain.
dns-wizard-starting-setup = Starting DNS setup...
dns-wizard-verified-success = DNS records verified - all settings correct
dns-wizard-verified-missing = DNS records missing or incorrect - setup required
dns-wizard-created-success = DNS records created or updated successfully
dns-wizard-already-exists = DNS records already exist (no changes needed)
dns-wizard-verifying = Verifying DNS records...
dns-wizard-setting-up = Setting up DNS records...
dns-wizard-loading-domains = Loading domains...
dns-wizard-adding-domain = Adding domain...
dns-wizard-connected-label = Connected:

# DNS/Mycart Drawer
drawer-operation-history = Operation History

# Mycart Tab
mycart-heading = Dure-Mycart
mycart-description = Manage Mycart admin settings with mycart API access.
mycart-button-add = Add Mycart
mycart-button-refresh = Refresh
mycart-no-profile = No profile selected
mycart-verifying = Verifying credentials...
mycart-wasm-unavailable = Mycart management not available on WASM
mycart-table-col-site = Site
mycart-table-col-operations = Operations
mycart-button-crontab = Crontab
mycart-button-delete = Delete
mycart-button-check-mycart = Check Mycart
mycart-button-check-xmpp = Check XMPPProxy
mycart-button-check-fail2ban = Check Fail2BanRS

# Re-authenticate Platform Dialog
reauth-platform-title = Re-authenticate Platform
reauth-platform-heading = Re-authenticate to Google Cloud
reauth = Re-authenticate

# DNS Tab
dns-main-heading = DNS Domains
dns-main-desc = Manage DNS domains with Cloudflare integration.
dns-button-add = Add DNS
dns-button-add-tooltip = Add new DNS with automated Cloudflare setup
dns-main-empty = No DNS domains configured. Click 'Add DNS' to get started.

# DNS Table
dns-table-col-domain = Domain
dns-table-col-operations = Operations

# DNS Operation Buttons
dns-button-check-ns = Check NS
dns-button-check-ns-tooltip = Check nameserver records
dns-button-check-settings = Check Settings
dns-button-check-settings-tooltip = Verify DNS records
dns-button-https-check = HTTPS Check
dns-button-https-check-tooltip = Test HTTPS connection
dns-button-delete = Delete
dns-button-delete-tooltip = Remove this DNS domain

# DNS NS Check Dialog
dns-dialog-ns-title = NS Server Check
dns-dialog-ns-querying = Querying NS records...
dns-dialog-ns-found = Found { $count } NS record(s)
dns-dialog-ns-not-found = ✗ No NS records found
dns-error-parse-response = Failed to parse DNS response: { $error }
dns-error-query-failed = DNS query failed: { $error }
dns-error-unknown = Unknown error

# DNS Settings Dialog
dns-dialog-settings-title = DNS Settings Check
dns-dialog-settings-checking = Checking all DNS records...
dns-dialog-settings-verification = DNS Record Verification
dns-dialog-settings-col-type = Type
dns-dialog-settings-col-name = Name
dns-dialog-settings-col-expected = Expected
dns-dialog-settings-col-actual = Actual
dns-dialog-settings-col-status = Status
dns-dialog-settings-not-found = (not found)
dns-button-set-records = Set Correct Records
dns-button-set-records-note = (Not implemented - requires Cloudflare API token)
dns-status-not-implemented = ⚠ Cloudflare API check not implemented
dns-status-missing-a-record = Missing: A record for root domain
dns-status-missing-cname = Missing: A/CNAME for www subdomain
dns-settings-all-configured = ✓ All DNS records configured correctly

# DNS HTTPS Check Dialog
dns-dialog-https-title = HTTPS Connection Check
dns-dialog-https-checking = Checking DNS resolution...
dns-dialog-https-ok = ✓ Resolves Correctly
dns-dialog-https-mismatch = ✗ Resolution Mismatch
dns-dialog-https-resolved-ip = Resolved IP:
dns-dialog-https-expected-ip = Expected IP:
dns-dialog-https-matches-vm = Matches VM:
dns-dialog-https-yes = Yes
dns-dialog-https-no = No
dns-dialog-https-na = N/A
dns-dialog-https-error-prefix = Error:

# DNS Drawer Tabs
dns-drawer-tab-status = Status
dns-drawer-tab-logs = Logs
dns-drawer-tab-operations = Operations

# DNS Wizard Dialog - Step Headers
dns-wizard-step-oauth = 1. OAuth
dns-wizard-step-domain = 2. Domain
dns-wizard-step-vm = 3. VM Config
dns-wizard-step-confirm = 4. Confirm

# DNS Wizard - OAuth Step
dns-wizard-oauth-title = Connect Cloudflare Account
dns-wizard-oauth-desc = Connect your Cloudflare account to manage DNS:
dns-wizard-oauth-button = Open OAuth Screen
dns-wizard-oauth-account-id = Account ID:
dns-wizard-oauth-connected = Account connected
dns-wizard-oauth-connected-email = Connected: { $email }
dns-wizard-oauth-verified = API connection verified
dns-wizard-oauth-token-verified = API token verified
dns-wizard-oauth-fetching = Fetching account info...
dns-wizard-oauth-auto-account = Auto-populated Account ID: { $id } ({ $name })
dns-wizard-oauth-account-info = Account: { $email } (ID: { $id })
dns-wizard-oauth-error = Error: OAuth failed: { $error }
dns-wizard-oauth-error-token = Error: Invalid API token
dns-wizard-oauth-error-browser = Error: Failed to open browser: { $error }
dns-wizard-oauth-loading = Loading: Waiting for OAuth authorization...
dns-wizard-oauth-no-token = No OAuth token available

# DNS Wizard - Domain Step
dns-wizard-domain-register = I want to register domain
dns-wizard-domain-have = I have domain
dns-wizard-domain-label = Domain:
dns-wizard-domain-checking = Checking availability: { $domain }
dns-wizard-domain-loading = Loading domains...
dns-wizard-domain-loaded = Loaded { $count } domains
dns-wizard-domain-adding = Adding domain...
dns-wizard-domain-added = Added domain: { $domain }
dns-wizard-domain-connecting = Connecting existing domain: { $domain }
dns-wizard-domain-checking-ns = Checking nameservers...
dns-wizard-domain-ns-verified = Nameservers verified (stub)
dns-wizard-domain-error-fetch = Error: Failed to fetch domains: { $error }
dns-wizard-domain-error-add = Error: Failed to add domain: { $error }
dns-wizard-domain-no-selection = No domain selected

# DNS Wizard - VM Config Step
dns-wizard-vm-no-platforms = No platforms available. Please add a platform in Platform tab first.
dns-wizard-vm-default-settings = Default settings:
dns-wizard-vm-no-ip = No VM IP available
dns-wizard-vm-no-zone = No zone ID available
dns-wizard-vm-dns-missing = DNS records missing or incorrect - setup required
dns-wizard-vm-dns-exists = DNS records already exist (no changes needed)
dns-wizard-vm-dns-created = DNS records created or updated successfully
dns-wizard-vm-dns-verified = DNS records verified - all settings correct
dns-wizard-vm-error-setup = Error: Failed to setup DNS records: { $error }
dns-wizard-vm-error-verify = Error: Verification failed: { $error }
dns-wizard-vm-check-failed = Check failed: { $error }

# SSH Tab
ssh-main-heading = SSH Hosts
ssh-main-desc = Manage SSH host connections and services.
ssh-button-add = Add SSH Host

# SSH Table
ssh-table-col-host = Host
ssh-table-col-operations = Operations

# SSH Operation Buttons - Row 1
ssh-button-refresh = Refresh
ssh-button-refresh-tooltip = Refresh SSH host status
ssh-button-ssh-check = SSH Check
ssh-button-ssh-check-tooltip = Test SSH connection
ssh-button-edit = Edit
ssh-button-edit-tooltip = Edit SSH host configuration
ssh-button-delete = Delete
ssh-button-delete-tooltip = Delete SSH host

# SSH Operation Buttons - Row 2 (Host & Docker)
ssh-button-check-host = Check Host
ssh-button-check-host-tooltip = Check host system packages
ssh-button-install-host = Install Host
ssh-button-install-host-tooltip = Install required host packages
ssh-button-check-docker = Check Docker
ssh-button-check-docker-tooltip = Check Docker installation
ssh-button-install-docker = Install Docker
ssh-button-install-docker-tooltip = Install Docker on remote host
ssh-button-remove-docker = Remove Docker
ssh-button-remove-docker-tooltip = Uninstall Docker from remote host

# SSH Operation Buttons - Row 3 (Dure)
ssh-button-check-dure = Check Dure
ssh-button-check-dure-tooltip = Check Dure service status
ssh-button-install-dure = Install Dure
ssh-button-install-dure-tooltip = Install Dure service
ssh-button-remove-dure = Remove Dure
ssh-button-remove-dure-tooltip = Uninstall Dure service
ssh-button-disabled-no-connection = SSH not connected

# SSH Add Host Dialog
ssh-dialog-add-title = Add SSH Host
ssh-dialog-add-heading = Configure a new SSH host connection:
ssh-dialog-add-host-label = user@ip:
ssh-dialog-add-port-label = Port:
ssh-dialog-add-use-password = Use password authentication
ssh-dialog-add-password-label = Password:
ssh-dialog-add-su-password-label = Sudo Password:
ssh-dialog-add-use-key = Use private key authentication
ssh-dialog-add-key-path-label = Private key path:
ssh-dialog-add-key-no-file = No file selected

# SSH Edit Host Dialog
ssh-dialog-edit-title = Edit SSH Host
ssh-dialog-edit-heading = Edit SSH host connection:

# SSH Drawer Tabs
ssh-drawer-tab-status = Status
ssh-drawer-tab-logs = Logs
ssh-drawer-tab-operations = Operations
ssh-drawer-tab-host = Host
ssh-drawer-tab-docker = Docker
ssh-drawer-tab-dure = Dure

# SSH Drawer Status Tab
ssh-drawer-status-ip = IP
ssh-drawer-status-ssh = SSH
ssh-drawer-status-base = Base
ssh-drawer-status-docker = Docker
ssh-drawer-status-dure = Dure
ssh-drawer-status-connected = Connected
ssh-drawer-status-disconnected = Disconnected
ssh-drawer-status-not-checked = Not checked
ssh-drawer-status-installed = Installed
ssh-drawer-status-not-installed = Not Installed
ssh-drawer-status-failed = Failed ({ $error })

# SSH Drawer Logs Tab
ssh-drawer-logs-heading = SSH Host Logs
ssh-drawer-logs-col-date = Date
ssh-drawer-logs-col-operation = Operation
ssh-drawer-logs-col-system = System
ssh-drawer-logs-col-status = Status
ssh-drawer-logs-col-duration = Duration
ssh-drawer-logs-col-error = Error

# SSH Drawer Host Tab
ssh-drawer-host-heading = Host Information
ssh-drawer-host-refresh = Refresh

# SSH Drawer Docker Tab
ssh-drawer-docker-heading = Docker Containers
ssh-drawer-docker-refresh = Refresh

# SSH Drawer Dure Tab
ssh-drawer-dure-heading = Dure (mycart) Status
ssh-drawer-dure-refresh = Refresh

# SSH Error Messages
ssh-error-load-config = Failed to load config: { $error }
ssh-error-save-config = Failed to save config: { $error }
ssh-error-host-exists = Host { $host } already exists
ssh-error-invalid-port = Invalid port '{ $port }': { $error }
ssh-error-no-profile = No active profile - please select or create a profile first

# Common actions
action-cannot-be-undone = This action cannot be undone!
button-restart = Restart
button-edit = Edit
button-create = Create

# Platform Tab - Firewall Dialog
platform-firewall-dialog-title = Manage Firewall Rules
platform-firewall-current-ip = Current IP: { $ip }
platform-firewall-fetching-ip = Fetching current IP...
platform-firewall-no-rules = No firewall rules found
platform-firewall-rules-count = { $count } firewall rules
platform-firewall-direction-priority = Direction: { $direction } | Priority: { $priority }
platform-firewall-sources = Sources: { $sources }
platform-firewall-allowed-list = Allowed: { $allowed }
platform-firewall-whitelisted =  Whitelisted ({ $ip })
platform-firewall-not-whitelisted =  Not whitelisted ({ $ip })
platform-firewall-not-whitelisted-simple =  Not whitelisted
platform-firewall-status-unknown = ? Status unknown
platform-firewall-ip-failed = ? Failed to get IP
platform-firewall-not-connected = Not connected

# Platform Tab - Add/Edit Firewall Rule Dialog
platform-firewall-edit-title = Edit Firewall Rule
platform-firewall-updating = Updating firewall rule...
platform-firewall-creating = Creating firewall rule...
platform-firewall-field-name = Name *
platform-firewall-field-name-hint = e.g., allow-ssh-from-office
platform-firewall-field-name-error = Name is required
platform-firewall-field-network = Network *
platform-firewall-field-network-hint = e.g., default
platform-firewall-field-network-error = Network is required
platform-firewall-field-direction = Direction *
platform-firewall-field-direction-hint = INGRESS or EGRESS
platform-firewall-field-direction-error = Must be INGRESS or EGRESS
platform-firewall-field-priority = Priority (e.g., 1000 - lower = higher priority)
platform-firewall-field-src-ranges = Source IP Ranges (e.g., 203.0.113.0/24, 198.51.100.42/32)
platform-firewall-field-dest-ranges = Destination Ranges (e.g., 0.0.0.0/0)
platform-firewall-field-allowed = Allowed Protocols *
platform-firewall-field-allowed-hint = e.g., tcp:22, tcp:80, tcp:443, icmp
platform-firewall-field-allowed-error = Either allowed or denied rules required
platform-firewall-field-allowed-format-error = Invalid format: use protocol or protocol:port (e.g. tcp:22, icmp, 6, udp:80-443)
platform-firewall-field-denied = Denied Protocols
platform-firewall-field-denied-hint = e.g., tcp:23 — optional
platform-firewall-field-src-tags = Source Tags (e.g., web-server, api-backend)
platform-firewall-field-src-svc = Source Service Account (e.g., app@project.iam.gserviceaccount.com)
platform-firewall-field-target-tags = Target Tags (e.g., http-server, https-server)
platform-firewall-field-target-svc = Target Service Account (e.g., vm@project.iam.gserviceaccount.com)

# Platform Tab - VM Hover Tooltips
platform-hover-manage-firewall = Manage Firewall Rules
platform-hover-restart-vm = Restart VM
platform-hover-delete-vm = Delete VM

# Platform Tab - Restart VM Confirm Dialog
platform-restart-vm-title = Confirm Restart
platform-restart-vm-question = Restart VM '{ $name }'?
platform-restart-vm-warning = The VM will be temporarily unavailable during restart.

# Platform Tab - Delete VM Dialog
platform-delete-vm-dialog-title = Delete VM
platform-delete-vm-hard-delete = Skip graceful shutdown
platform-delete-vm-hard-delete-desc = VM will be terminated immediately without graceful shutdown

# Platform Tab - Delete Platform Dialog
platform-delete-platform-question = Are you sure you want to delete platform '{ $name }'?
platform-delete-platform-vm-count = This will also remove { $count } VM(s) from config!
platform-delete-platform-vm-note = Note: VMs will be removed from config but NOT deleted from GCP.
platform-delete-platform-delete-vms = Delete VMs from GCP
platform-delete-platform-delete-project = Delete GCP project

# Platform Tab - SSH Entry Notification
platform-ssh-created-title = SSH Entries Created
platform-ssh-created-text = Created { $count } new SSH entries from VM scan

# DNS Wizard - CDN Mode Step
dns-wizard-cdn-behind-title = Behind CDN
dns-wizard-cdn-behind-subtitle = Proxied A records only — hides server IP, XMPP won't work
dns-wizard-cdn-bare-title = Bare Host
dns-wizard-cdn-bare-subtitle = Full XMPP records, fail2ban/WAF protection, server IP exposed

# SSH Drawer - Status Tab Labels
ssh-drawer-check-host = Check Host
ssh-drawer-check-docker = Check Docker
ssh-drawer-check-dure = Check Dure
ssh-drawer-status-succeed = Succeed
ssh-drawer-status-failed-simple = Failed
ssh-drawer-status-cant-connect = Can't connect ({ $error })
ssh-drawer-tunnel = Tunnel
ssh-drawer-tunnel-incomplete = Enabled (config incomplete)

# SSH Tab - Tunnel Toggle Button
ssh-tunnel-on = Tunnel: ON
ssh-tunnel-off = Tunnel: OFF
ssh-tunnel-toggle-tooltip = Toggle SSH tunnel

# SSH - Remove Docker Confirm Dialog
ssh-remove-docker-title = Confirm Remove Docker
ssh-remove-docker-question = Remove Docker from host '{ $host }'?
ssh-remove-docker-warning = This will remove Docker and all containers. This action cannot be undone.

# SSH - Remove Dure Dialog
ssh-remove-dure-title = Remove Dure
ssh-remove-dure-question = Remove Dure from host: { $host }
ssh-remove-dure-delete-data = Delete data directories (/srv/dure-mycart and /srv/data)
ssh-remove-dure-warning = Warning: Deleting data cannot be undone!

# Mycart - Crontab Dialog
mycart-crontab-title = Manage Crontab Jobs
mycart-crontab-site = Site:
mycart-crontab-error = Error: { $error }
mycart-crontab-loading = Loading crontab jobs...
mycart-crontab-empty = No crontab jobs found.

# Mycart - Operation States
mycart-checking-mycart = Checking DureMycart
ssh-error-wasm-not-supported = SSH management not available on WASM
ssh-error-wasm = SSH management not available on WASM
ssh-error-unknown = Unknown error

# Common Dialog Buttons (reuse existing where possible)
button-add = Add
button-save = Save
button-cancel = Cancel
button-close = Close
button-ok = OK
button-bind = Bind
button-next = Next
button-next-arrow = Next →
button-back-configure = ← Back to Configure
button-create-server = Create Server
button-manage-ips = Manage IPs in GCP Console
button-add-my-ip = Add My IP
button-remove-ip = Remove IP...
button-flush-ips = Flush All IPs
button-remove = Remove
button-refresh-cache = Refresh Cache
button-clear-expired = Clear Expired
button-encrypt = Encrypt
button-decrypt = Decrypt
button-load = Load
button-delete-selected = Delete Selected
button-add-site = Add Site
button-add-domain = Add Domain
button-add-record = Add Record
button-nameservers = Nameservers
button-add-ns-provider = Add Nameserver Provider
button-connect-gcloud = Connect to Google Cloud
button-query = Query
button-search = Search
button-setup-dns = Setup DNS
button-star = Star
button-like = Like
button-settings = Settings
button-share = Share
button-featured = Featured
button-download = Download
button-long-tooltip = Long Tooltip

# Platform Tab

## Main UI
platform-main-heading = Cloud Platforms
platform-main-desc = Manage cloud service platforms GCP for deployment and hosting.
platform-button-add = Add Platform
platform-main-empty = No platforms configured. Click 'Add Platform' to get started.

## Table
platform-table-col-project = Project
platform-table-col-operations = Operations

## Operation Buttons
platform-button-refresh = Refresh
platform-button-refresh-tooltip = Refresh platform data
platform-button-reauth = Re-auth
platform-button-reauth-tooltip = Re-authenticate to Google Cloud
platform-button-billing = Billing
platform-button-billing-tooltip = Estimated Billing
platform-button-delete = Delete
platform-button-delete-tooltip = Delete Platform

# Platform tab - Operations
platform-button-firewall = Firewall
platform-button-restart = Restart
platform-button-del-vm = Del VM

# Platform tab - Add dialog
platform-add-configure = Configure a new cloud platform:
platform-add-type = Type:
platform-add-project = Project:
platform-add-project-id = New Project ID:
platform-add-oauth-waiting = Waiting for authorization...
platform-add-oauth-complete = Please complete the OAuth flow in your browser.
platform-add-oauth-connect = Connect to Google Cloud
platform-add-oauth-url = OAuth URL (copy to browser if needed):

# Platform tab - Progress
platform-progress-heading = Initialization Progress
platform-progress-platform = Platform:

# Platform tab - Delete VM dialog
platform-delete-vm-confirm = Confirm Deletion
platform-delete-vm-question = Are you sure you want to delete VM '{$name}'?
platform-delete-vm-zone = Zone: {$zone}
platform-delete-vm-select = Select VM to Delete
platform-delete-vm-none = No VMs found in this project.
platform-delete-vm-found = Found {$count} VM(s):
platform-delete-vm-yes = Yes, Delete
platform-delete-vm-cancel = Cancel
platform-delete-vm-next = Next
platform-delete-vm-manage-ips = Manage IPs in GCP Console

# Platform tab - Select Project dialog
platform-select-project-heading = Select Project
platform-select-project-none = No projects found
platform-select-project-button = Select
platform-create-new-project = Create New Project

# Platform tab - Drawer
platform-drawer-no-vms = This platform has no VMs configured.

# Platform tab - Billing dialog
platform-billing-heading = Monthly Total Cost (Last 3 Months)
platform-billing-project-id = Project ID:
platform-billing-loading = Loading billing data...
platform-billing-no-table = BigQuery billing export table does not exist yet.
platform-billing-error = Error:
platform-billing-help = To enable BigQuery billing export:
platform-billing-no-data = No billing data found for the current month.

## Platform Drawer
platform-drawer-status-refreshed = Refreshed
platform-drawer-status-ip = IP
platform-drawer-status-no-ip = No external IP
platform-drawer-status-updating = Updating...
platform-drawer-status-firewall = Firewall
platform-drawer-status-ssh = SSH
platform-drawer-status-no-vm = No VM created
platform-drawer-status-no-project = No project selected
platform-drawer-status-vm = VM
platform-drawer-status-project = Project

platform-drawer-menu-ssh = SSH
platform-drawer-menu-copy-ssh = Copy SSH Command
platform-drawer-menu-copy-key = Copy Private Key
platform-drawer-menu-copy-ip = Copy IP Address

platform-drawer-ssh-not-found = Not found in keyring
platform-drawer-ssh-key-label = SSH Key

platform-drawer-time-just-now = just now
platform-drawer-time-min-ago = {$minutes} min ago
platform-drawer-time-hours-ago = {$hours} hours ago
platform-drawer-time-days-ago = {$days} days ago

platform-drawer-logs-title = Operation History
platform-drawer-logs-level-all = All
platform-drawer-logs-level-debug = DEBUG
platform-drawer-logs-level-info = INFO
platform-drawer-logs-level-warn = WARN
platform-drawer-logs-level-error = ERROR

## SSH Tab & Drawer
ssh-operation-refresh = Refresh
ssh-operation-ssh-check = SSH Check
ssh-operation-host-check = Host Check
ssh-operation-install-host = Install Host
ssh-operation-docker-check = Docker Check
ssh-operation-install-docker = Install Docker
ssh-operation-remove-docker = Remove Docker
ssh-operation-dure-check = Dure Check
ssh-operation-install-dure = Install Dure
ssh-operation-remove-dure = Remove Dure

ssh-status-checking = Checking...
ssh-status-installing = Installing...
ssh-status-installed = Installed ({$version})
ssh-status-failed = Failed ({$error})

ssh-host-info-title = Host Information
ssh-host-info-os = OS: {$os}
ssh-host-info-uptime = Uptime: {$uptime}
ssh-host-info-ip = External IP: {$ip}
ssh-host-info-load = Load: {$load}
ssh-host-info-memory = Memory: {$memory}
ssh-host-info-disk = Disk: {$disk}

ssh-logs-title = SSH Host Logs
ssh-logs-network-title = Network Log (last 100 lines)

ssh-op-last-operation = Last Operation
ssh-op-operation = Operation
ssh-op-completed = {$operation} completed ({$seconds}s ago)
ssh-op-failed = {$operation} failed
ssh-op-in-progress = {$operation} ({$seconds}s)


dns-check-ns-title = NS Check
dns-check-ns-found = Found {$count} NS record(s)
dns-check-ns-none = No NS records found
dns-check-ns-error = DNS query failed: {$error}
dns-check-ns-parse-error = Failed to parse DNS response: {$error}

dns-check-settings-title = Settings Check
dns-check-settings-root = A record for root domain
dns-check-settings-www = A/CNAME record for www subdomain
dns-check-settings-cloudflare = Cloudflare API check not yet implemented - needs zone_id and API token

dns-check-https-title = HTTPS Check
dns-check-https-success = HTTPS connection successful
dns-check-https-failed = HTTPS connection failed: {$error}

dns-wizard-step1-title = Step 1: Cloudflare Authentication
dns-wizard-step1-desc = Connect your Cloudflare account to manage DNS:
dns-wizard-step1-oauth-wait = Waiting for OAuth authorization...
dns-wizard-step1-oauth-complete = Please complete the authorization in your browser.
dns-wizard-step1-oauth-redirect = You will be redirected to Cloudflare to authorize access.
dns-wizard-step1-connected = Connected: {$email}
dns-wizard-step1-account-connected = Account connected
dns-wizard-step1-account-verified = API connection verified
dns-wizard-step1-account-verifying = Verifying API connection...
dns-wizard-step1-account-id = Account ID:
dns-wizard-step1-account-required = Warning: Account ID required to continue

dns-wizard-button-close = Close
dns-wizard-button-next = Next
dns-wizard-button-previous = Previous
dns-wizard-button-oauth = Open OAuth Screen
dns-wizard-waiting = Waiting for operations...

dns-wizard-progress-oauth-success = Success: OAuth successful
dns-wizard-progress-oauth-error = Error: OAuth failed: {$error}
dns-wizard-progress-loading = Loading: Waiting for OAuth authorization...

# Platform Tab
platform-button-add-vm = Add VM
platform-button-add-vm-tooltip = Add VM
platform-button-bind-vm = Bind VM
platform-button-bind-vm-tooltip = Bind VM to Platform

platform-drawer-ssh-copy-ip = Copy IP Address

## Platform Drawer Tabs
platform-drawer-tab-status = Status
platform-drawer-tab-logs = Logs
platform-drawer-tab-operations = Operations

## Drawer Logs Tab
platform-drawer-logs-heading = Project Logs
platform-drawer-logs-level = Level:
platform-drawer-logs-loading = Loading logs...
platform-drawer-logs-no-project = No project selected
platform-drawer-logs-empty = No logs available

## Drawer Operations Tab
platform-drawer-ops-heading = Operation History
platform-drawer-ops-loading = Loading operations...
platform-drawer-ops-empty = No operations logged
platform-drawer-ops-col-date = Date
platform-drawer-ops-col-operation = Operation
platform-drawer-ops-col-system = System
platform-drawer-ops-col-status = Status
platform-drawer-ops-col-duration = Duration
platform-drawer-ops-col-error = Error

platform-drawer-ops-status-running = ⏳ Running
platform-drawer-ops-status-success = ✓ Success
platform-drawer-ops-status-failed = ✗ Failed

## Bind VM Dialog
platform-dialog-bind-title = Bind VM
platform-dialog-bind-heading = Bind VM to Platform
platform-dialog-bind-loading = Loading VMs from GCP...
platform-dialog-bind-no-vms = No VMs found
platform-dialog-bind-select = Select VM to bind ({ $count })

## Error Messages
platform-error-no-profile = No active profile - please select or create a profile first
platform-error-read-config = Failed to read config: { $error }
platform-error-save-config = Failed to save config: { $error }
platform-error-parse-config = Failed to parse config as V1 or V2: V2 error: { $v2_error }, V1 error: { $v1_error }

## Platform Drawer - Additional
platform-drawer-status-email = Email
platform-drawer-status-project-singular = project
platform-drawer-status-project-plural = projects
platform-drawer-status-project-unknown = ? projects

## Billing Dialog
platform-billing-title = Estimated Billing
platform-billing-monthly-total = Monthly Total Net Cost (including all credits) - { $count } record(s)

## SSH Drawer - Status Tab
ssh-drawer-status-operation = Operation
ssh-drawer-status-last-operation = Last Operation
ssh-op-completed-ago = { $operation } completed ({ $seconds }s ago)
ssh-op-failed-text = { $operation } failed
ssh-op-in-progress-text = { $operation } ({ $seconds }s)

## SSH Drawer - Tab Placeholders
ssh-host-placeholder = Click 'Check Base' to retrieve system status
ssh-docker-placeholder = Click 'Check Docker' to retrieve container status
ssh-dure-placeholder = Click 'Check Dure' to retrieve compose logs

## SSH Drawer Menu Actions (match platform pattern)
ssh-drawer-menu-copy-ssh = Copy SSH Command
ssh-drawer-menu-copy-key = Copy Private Key
ssh-drawer-menu-copy-ip = Copy IP Address
ssh-drawer-ssh-key-label = SSH Key
ssh-drawer-ssh-not-found = Not found in keyring

## Operations Table (used in Platform, SSH, DNS drawers)
ops-col-date = Date
ops-col-operation = Operation
ops-col-system = System
ops-col-status = Status
ops-col-duration = Duration
ops-col-error = Error
ops-no-operations = No operations yet
ops-status-running = Running
ops-status-success = Success
ops-status-failed = Failed

## DNS Status Tab Attributes
dns-status-domain = Domain
dns-status-provider = Provider
dns-status-platform-binding = Platform Binding
dns-status-platform-id = Platform ID
dns-status-platform = Platform
dns-status-vm-name = VM Name
dns-status-vm-ip = VM IP
dns-status-check-status = Check Status
dns-status-ns-check = NS Check
dns-status-settings-check = Settings Check
dns-status-https-check = HTTPS Check
dns-status-not-bound = Not bound
dns-status-not-checked = Not checked
dns-status-using-cloudflare = Using Cloudflare - { $nameservers }
dns-status-not-using-cloudflare = Not using Cloudflare
dns-status-all-records-configured = All records configured
dns-status-missing-records = { $count } missing records - { $list }
dns-status-resolves-to-vm = Resolves to { $ip } (VM IP)
dns-status-resolves-correctly = Resolves correctly
dns-status-resolves-mismatch = Resolves to { $resolved } (expected { $expected })
dns-status-not-resolve-to-vm = Does not resolve to VM
dns-logs-heading = DNS Operation Logs

## DNS Operations Column - Refresh Button
dns-button-refresh = Refresh
dns-button-refresh-tooltip = Run all DNS checks (NS, Settings, HTTPS)

## DNS Settings Check Dialog
dns-settings-dialog-title = DNS Settings Check
dns-settings-status-heading = DNS Configuration Status
dns-settings-all-ok = ✓ All DNS records are configured correctly
dns-settings-incomplete = ⚠ DNS configuration incomplete
dns-settings-missing-label = Missing records:
dns-settings-error = Error: {$error}
dns-settings-auth-button = Authenticate with Cloudflare
dns-settings-setup-prompt = You can setup these DNS records automatically:
dns-settings-setup-button = Setup DNS Records
dns-settings-checking = Checking DNS settings...
dns-settings-op-log-label = Operation Log:

## Logs Renderer
logs-no-logs-yet = No logs yet


# Firewall Management
firewall-dialog-title = Manage Firewall Rules
firewall-current-ip = Current IP
firewall-warning-ip-missing = current IP is not on the list
firewall-warning-full-access = { $count } IPs have full access (0.0.0.0/0)
firewall-warning-ssh-access = { $count } IPs have SSH access
firewall-warning-http-missing = HTTP port (80) not exposed
firewall-warning-https-missing = HTTPS port (443) not exposed
firewall-validation-title = Warnings & Validations
firewall-button-add-row = Add Row
firewall-button-delete-selected = Delete Selected
firewall-button-reset = Reset
firewall-add-dialog-title = Add Firewall Rule
firewall-field-name = Name
firewall-field-network = Network
firewall-field-direction = Direction
firewall-field-priority = Priority
firewall-field-source-ranges = Source Ranges
firewall-field-dest-ranges = Dest Ranges
firewall-field-allowed = Allowed
firewall-field-denied = Denied
firewall-field-source-tags = Source Tags
firewall-field-source-svc-acct = Source Service Accounts
firewall-field-target-tags = Target Tags
firewall-field-target-svc-acct = Target Service Accounts

# Common Navigation Buttons
later = Later
next = Next
previous = Previous
back = Back
finish = Finish

# Profile Management
no-profile-selected = No profile selected
profile-delete-title = Delete Profile
profile-delete-heading = Confirm Profile Deletion
profile-delete-message = Are you sure you want to delete this profile?
profile-delete-warning = This action cannot be undone

# Platform Wizard
platform-wizard-title = Add Platform Wizard
platform-wizard-oauth-title = Connect to Google Cloud
platform-wizard-oauth-desc = Authorize access to your Google Cloud account
platform-wizard-project-title = Select Project
platform-wizard-project-desc = Choose an existing project or create a new one
platform-wizard-reauth-project-desc = Re-authenticating for project:
platform-wizard-wrong-account-hint = Please click "Connect Google Account" again and sign in with the expected account.
platform-add-project-existing = Use Existing Project
platform-add-project-new = Create New Project
platform-wizard-confirm-title = Confirm Details
platform-wizard-confirm-desc = Review your platform configuration
platform-wizard-success-title = Platform Added
platform-wizard-success-desc = Your platform has been successfully added

# Platform Operations
platform-billing-refresh = Refresh Billing
platform-drawer-status-not-connected = Not Connected

# DNS Operations
dns-operation-check-ns = Check NS Records
dns-operation-check-settings = Check Settings
dns-operation-check-https = Check HTTPS
dns-oauth-starting = Starting OAuth...
dns-oauth-success = OAuth Successful
dns-create-starting = Creating domain...
dns-create-success = Domain Created Successfully

# SSH Operations
ssh-operation-base-check = Base Check
ssh-operation-install-base = Install Base

# Mycart Operations
mycart-add-title = Add Mycart Site
mycart-add-heading = Add a new mycart site with admin credentials
mycart-add-site-label = Site Address
mycart-add-email-label = Admin Email
mycart-add-password-label = Password
mycart-add-ssh-label = SSH Host
mycart-add-platform-label = Platform ID
mycart-add-ssh-placeholder = Select SSH host...
mycart-add-status-required = All fields are required
mycart-add-status-ssh-required = Please select an SSH host
mycart-add-status-invalid-domain = Enter a valid domain, e.g. example.com
mycart-add-status-no-profile = No profile selected
mycart-add-status-success = ✓ Site added successfully
mycart-add-status-failed = ✗ Failed: { $error }
mycart-add-verifying = Verifying credentials...

# Seller Info Tab
add-seller = Add Seller
no-sellers = No seller info yet. Click "Add Seller" to add one.
edit = Edit
col-business-name = Business Name
col-representative = Representative
col-reg-no = Registration No.
col-actions = Actions
col-operations = Operations
col-domain = Domain
seller-delete-linked = Cannot delete: this seller is linked to a domain.
confirm-delete = Confirm Delete
confirm-delete-seller = Delete this seller info? This cannot be undone.

# Seller Info Dialog
add-seller-info-title = Add Seller Info
edit-seller-info-title = Edit Seller Info
seller-business-name = Business Name *
seller-representative = Representative *
seller-reg-no = Business Reg. No. *
seller-phone = Business Phone
seller-address = Business Address
seller-remote-sales-reg = Remote Sales Reg. No.
seller-email = Business Email
seller-domain = Linked Domain
seller-required-fields-error = Business name, representative, and registration number are required.

# Add VM Dialog
add-vm-dialog-title = Add VM
add-vm-step-configure = Configure
add-vm-step-create = Create
add-vm-step-done = Done
add-vm-configure-heading = Configure Server
add-vm-instance-name = Instance Name
add-vm-name-valid = ✓ Valid name
add-vm-name-invalid = Name must start with a letter; only lowercase letters, numbers, hyphens allowed
add-vm-source-image = Source Image
add-vm-loading-images = Loading images…
add-vm-disk-size = Disk Size (GB)
add-vm-disk-min = Minimum: 10 GB
add-vm-swap-size = Swap Size (GB)
add-vm-swap-auto-hint = Auto
add-vm-swap-hint = Leave empty for automatic (0–8 GB)
add-vm-region = Region
add-vm-zone = Zone
add-vm-machine-type = Machine Type
add-vm-external-ip = External IP
add-vm-ip-ephemeral = Ephemeral (auto-assigned)
add-vm-complete-all-fields = Complete all fields to continue
add-vm-creating-heading = Creating Server
add-vm-creating-wait = Creating your GCP Compute Engine instance…
add-vm-creating-time = This usually takes 1–2 minutes.
add-vm-complete-heading = Setup Complete
add-vm-complete-running = ✓ Instance is RUNNING and ready to use!
add-vm-next-steps = Next steps
add-vm-next-step-ssh = SSH key already configured for root access
add-vm-next-step-firewall = Set up firewall rules if needed
add-vm-next-step-app = Install your application
add-vm-view-console = View in GCP Console
add-vm-no-instance-info = Instance information not available
add-vm-creation-failed-hint = The creation may have failed. Check the GCP Console.
add-vm-error-heading = Error
add-vm-fix-one-time = To fix this (one-time setup):
add-vm-enable-api-step1 = Open the GCP Console link above
add-vm-enable-api-step2 = Click "Enable API"
add-vm-enable-api-step3 = Wait a few minutes for changes to propagate
add-vm-enable-api-step4 = Return here and click "Create Server" again
add-vm-enable-api-note = Note: This needs to be done once per GCP project.
add-vm-start-over = ← Start Over

# Install Env Dialog
install-env-title = Configure Env — { $site }
env-domain = Domain *
env-seller = Seller Info *
env-fields-heading = Environment Variables
env-applied-ok = .env written successfully.
env-select-required = Domain and Seller Info are required.
applying = Applying…
apply = Apply
configure-env = Configure Env
