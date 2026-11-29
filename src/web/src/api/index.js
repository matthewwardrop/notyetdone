import { DEFAULT_USER_ID, DEFAULT_WORKSPACE_ID, NydApiClient, TaskDbApiClient } from './client.js';
import { attachMethods as attachAuth } from './auth.js';
import { attachMethods as attachAdmin } from './admin.js';
import { attachMethods as attachWorkspaces } from './workspaces.js';
import { attachMethods as attachEntities } from './entities.js';
import { attachMethods as attachSync } from './sync.js';

attachAuth(NydApiClient);
attachAdmin(NydApiClient);
attachWorkspaces(NydApiClient);
attachEntities(NydApiClient);
attachSync(NydApiClient);

export { DEFAULT_USER_ID, DEFAULT_WORKSPACE_ID, NydApiClient, TaskDbApiClient };
