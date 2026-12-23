module Main where

import Prelude

class Default a where
  default :: a

data Local = Local Int

size :: Local -> Int
size (Local n) = n

instance Default Local where
  default = Local inner
    where
    inner = size default

data Repeated = Repeated

second :: forall a b. a -> b -> b
second _ b = b

instance Default Repeated where
  default = second (\_ -> (default :: Repeated)) (default :: Repeated)
