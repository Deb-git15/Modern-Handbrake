import onnx, sys, numpy as np
from onnx import numpy_helper as nh, helper as h, TensorProto as T, shape_inference
src,dst,half=sys.argv[1],sys.argv[2],sys.argv[3]=='1'
m=shape_inference.infer_shapes(onnx.load(src)); g=m.graph; out=[]; k=0
sh={v.name:[d.dim_value for d in v.type.tensor_type.shape.dim] for v in list(g.value_info)+list(g.output)+list(g.input)}
def con(name,v): g.initializer.append(nh.from_array(np.array(v,dtype=np.int64),name)); return name
def flat(x,k,s):  # 5-D matrices as a plain stack, DirectML multiplies at most 4-D
    r=f'flat{k}'; out.append(h.make_node('Reshape',[x,con(r+'s',[-1]+s[-2:])],[r])); return r
for n in g.node:
    if n.op_type=='Einsum':
        eq=[a.s for a in n.attribute if a.name=='equation'][0]; k+=1; a,b=n.input; A,B=sh[a],sh[b]; O=sh[n.output[0]]
        x,y=flat(a,f'{k}a',A),flat(b,f'{k}b',B)
        if eq==b'hbwpc,hbwqc->hbwpq': out.append(h.make_node('Transpose',[y],[y+'T'],perm=[0,2,1])); y+='T'
        out.append(h.make_node('MatMul',[x,y],[f'mm{k}'])); out.append(h.make_node('Reshape',[f'mm{k}',con(f'o{k}s',O)],n.output))
    else: out.append(n)
del g.node[:]; del g.value_info[:]; g.node.extend(out)
if half:
    def conv(t):
        if t.data_type==T.FLOAT:
            a=np.clip(nh.to_array(t),-65504,65504).astype(np.float16); t.CopyFrom(nh.from_array(a,t.name))
    keep={x for n in g.node if n.op_type=="Resize" for x in n.input[1:]} # sizes stay in full precision
    for i in g.initializer:
        if i.name not in keep: conv(i)
    I,O=g.input[0].name,g.output[0].name
    for n in g.node:
        for a in n.attribute:
            if a.type==onnx.AttributeProto.TENSOR and not (set(n.output)&keep): conv(a.t)
            if n.op_type=='Cast' and a.name=='to' and a.i==T.FLOAT: a.i=T.FLOAT16
        n.input[:]=[x+'_h' if x==I else x for x in n.input]; n.output[:]=[x+'_h' if x==O else x for x in n.output]
    ns=[h.make_node('Cast',[I],[I+'_h'],to=T.FLOAT16)]+list(g.node)+[h.make_node('Cast',[O+'_h'],[O],to=T.FLOAT)]
    del g.node[:]; g.node.extend(ns)
onnx.checker.check_model(m); onnx.save(m,dst); print('saved',len(g.node))
