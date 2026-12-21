module Main where

import Prelude (class Eq, (==))

compareWith :: forall a. Eq a => a -> a -> Boolean
compareWith left right = left == right
