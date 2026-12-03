import Base
import ./Edge.bend as Edge

def reuse(c: Edge.Cap, +requested: Edge.Rights) -> Edge.Cap & Edge.Cap:
  (Edge.attenuate(c, requested), Edge.attenuate(c, requested))
