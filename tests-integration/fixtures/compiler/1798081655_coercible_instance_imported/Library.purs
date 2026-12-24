module Library where

import Prim.Coerce as Qualified
import Reexport (class Coercible)

data Box a = Box a

type role Box nominal

instance Qualified.Coercible (Box Int) (Box String)

instance Coercible (Box Int) (Box Boolean)
