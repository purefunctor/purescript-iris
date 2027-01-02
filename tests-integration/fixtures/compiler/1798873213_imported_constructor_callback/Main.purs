module Main where

import Chain (Chain, visit)
import Data.Identity (Identity(..))
import Safe.Coerce (coerce)

rewrite :: (Chain -> Chain) -> Chain -> Chain
rewrite = coerce (visit :: _ -> _ -> Identity _)
