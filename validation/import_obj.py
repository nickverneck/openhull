"""After running hull_generator. uv run --with numpy==2.5.5 --with trimesh==5.2.5 validation/import_obj.py"""
import trimesh
for name, count in zip("ABC", (1,2,3)):
    mesh = trimesh.load_mesh(f"output/{name}-1.obj", process=False)
    assert mesh.is_volume and mesh.is_watertight and mesh.is_winding_consistent
    assert mesh.euler_number == count * 2
    print(name, len(mesh.faces), mesh.volume)
