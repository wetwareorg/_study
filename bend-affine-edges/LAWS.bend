import Base
import ./Edge.bend as Edge

law bit_attenuation:
  for old: Bool
  for requested: Bool
  {True{} == Edge.permits(old, Bool.and(old, requested)) : Bool}

law meet_attenuation:
  for old: Edge.Rights
  for requested: Edge.Rights
  {Edge.subset(old, Edge.rights(Edge.attenuate(Edge.Handle{old}, requested))) == True{} : Bool}
