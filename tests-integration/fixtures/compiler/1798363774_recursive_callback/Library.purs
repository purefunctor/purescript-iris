module Library (fold, observe) where

import Prelude ((-), (==))

foreign import observe :: Int -> Int

fold :: forall a. (a -> Int -> a) -> a -> Int -> a
fold step seed = go seed
  where
  go acc n = if n == 0 then acc else go (step acc n) (n - 1)
