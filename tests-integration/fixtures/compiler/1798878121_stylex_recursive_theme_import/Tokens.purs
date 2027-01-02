module Tokens where

import Iris.StyleX as StyleX

variables = StyleX.defineVars { accent: pick helper }

pick :: forall a. a -> String
pick _ = "navy"

helper :: forall a. a -> String
helper _ = let _ = variables in "x"
