// Builds the Dashboard's data/templates.json from the editor repository's sample project.
// Usage: node tools/make-templates.js <editor repo folder> [<dashboard repo folder>]
// (the Dashboard folder defaults to the one this script is in).
const fs = require('fs');
const path = require('path');
const app = process.argv[2];
const dash = process.argv[3] || path.join(__dirname, '..');
const read = (p) => fs.readFileSync(app + '/sample-project/' + p, 'utf8');
const node = (id, name, parent, children) => ({
  id, name, active: true, parent, children,
  position: { x: 0, y: 0, z: 0 }, rotation: { x: 0, y: 0, z: 0 }, scale: { x: 1, y: 1, z: 1 },
  layer: 33554432, components: [], tag: '',
});
const emptyScene = { name: 'main', root: 1, nodes: { '1': node(1, 'main', null, []) }, next_id: 2 };
const gitignore = 'build/\ntemp/\nlibrary/\nlocal/\nsettings/editor-local.json\n';
const templates = [
  {
    id: 'empty-2d',
    name: 'Empty 2D',
    description: 'An empty scene, ready for your own nodes and scripts.',
    files: {
      'assets/scenes/main.scene': JSON.stringify(emptyScene, null, 2) + '\n',
      'assets/scripts/.keep': '',
      '.gitignore': gitignore,
    },
  },
  {
    id: 'sample-2d',
    name: '2D Sample',
    description: 'A title screen with a button, sample components (Player, Health, ScriptableObject data) and sample prefabs (Slime, Coin and the Big Slime variant) and editor scripts showing a custom Inspector, a property drawer, a tool window and a menu item.',
    files: {
      'assets/scripts/Player.ts': read('assets/scripts/Player.ts'),
      'assets/scripts/Combat.ts': read('assets/scripts/Combat.ts'),
      'assets/scripts/EnemyConfig.ts': read('assets/scripts/EnemyConfig.ts'),
      'assets/data/Slime.asset': read('assets/data/Slime.asset'),
      'assets/editor/PlayerEditor.ts': read('assets/editor/PlayerEditor.ts'),
      'assets/prefabs/Slime.prefab': read('assets/prefabs/Slime.prefab'),
      'assets/prefabs/Coin.prefab': read('assets/prefabs/Coin.prefab'),
      'assets/prefabs/Big Slime.prefab': read('assets/prefabs/Big Slime.prefab'),
      '.gitignore': gitignore,
    },
  },
];
fs.mkdirSync(dash + '/data', { recursive: true });
fs.writeFileSync(dash + '/data/templates.json', JSON.stringify(templates, null, 2) + '\n');
console.log('templates written');
