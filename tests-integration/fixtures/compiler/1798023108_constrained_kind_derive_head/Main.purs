module Main where

import Prelude

class Nullary :: Show Int => Constraint
class Nullary

derive instance Nullary
