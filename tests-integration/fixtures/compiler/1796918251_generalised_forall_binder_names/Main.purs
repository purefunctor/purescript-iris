module Main where

import Data.Maybe (Maybe(..), fromMaybe)
import Helper (reexportedFromMaybe)
import Prelude (map, show)

aliasFromMaybe = fromMaybe

chainedFromMaybe = reexportedFromMaybe

mapShow = map show

unwrapWithDefault value = fromMaybe value Nothing

twoDefaults first second =
  { first: fromMaybe first Nothing
  , second: fromMaybe second Nothing
  }

applyDefault function value = function (fromMaybe value Nothing)

localIdentity value = value

applyScoped :: forall r. (forall s. s -> r) -> r
applyScoped f = f 0

scopedNothing :: forall s a. s -> Maybe a
scopedNothing _ = Nothing

promoted = applyScoped scopedNothing
