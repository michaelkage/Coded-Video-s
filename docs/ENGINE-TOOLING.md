# Interactive engine tooling profile

These systems are reserved for future interactive engine scenes, not dependencies of the offline video renderer.

| System | Role | Video-render counterpart |
|---|---|---|
| Jolt Physics | Multicore rigid bodies and contacts | Blender Bullet for offline debris |
| Terrain3D | Godot terrain sculpting and foliage | Blender fractal terrain and displacement |
| Effekseer (FXea in supplied ASR) | Real-time explosions and particles | Blender atmosphere/compositor and Rust shot-synchronous sound |
| Voxel Tools | Destructible terrain, caves and tunnels | Not required for polygonal fracture |
| Recast/Detour | Navigation meshes and crowd pathfinding | Not applicable until crowd scenes exist |

The machine-readable registry is engine-tooling.json. Keep adapters separate from the Rust MP4 renderer.
