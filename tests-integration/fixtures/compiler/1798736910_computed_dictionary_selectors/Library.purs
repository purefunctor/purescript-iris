module Library where

import Prelude

foreign import observe :: Int -> Int

newtype Tagged a = Tagged a

class Format a where
  format :: Int -> Tagged a -> String

instance Format Int where
  format n = let tag = observe n in \(Tagged value) -> show tag <> show value

instance Format a => Show (Tagged a) where
  show = format 7
