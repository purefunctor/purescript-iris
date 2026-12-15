module Main where

import Iris.Unique (Key, class Unique, unique)

both :: forall a b. Unique a => Unique b => { left :: Key a, right :: Key b }
both = { left: unique, right: unique }

bad :: forall a b. { left :: Key a, right :: Key b }
bad = both
