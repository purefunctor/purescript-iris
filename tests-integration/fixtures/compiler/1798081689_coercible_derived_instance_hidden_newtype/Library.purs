module Library (Hidden, visible) where

import Prim.Coerce (class Coercible)
import Safe.Coerce (coerce)

newtype Hidden = Hidden Int

derive newtype instance Coercible Int Hidden

visible :: Hidden
visible = coerce 1
