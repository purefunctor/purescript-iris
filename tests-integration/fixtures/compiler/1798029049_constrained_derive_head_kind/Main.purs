module Main where

import Prelude

foreign import data Any :: forall k. k

class Class :: forall k. k -> k
class Class a

derive instance Class (Any :: Show Int => Type)
