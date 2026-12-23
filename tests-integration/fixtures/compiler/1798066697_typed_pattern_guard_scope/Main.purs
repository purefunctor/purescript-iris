module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

nothing :: forall a. Maybe a
nothing = Nothing

annotatedFirst :: Boolean -> Effect Unit
annotatedFirst flag =
  let cell = unsafePerformEffect (Ref.new [])
  in case unit of
    _
      | (Just value :: forall a. Maybe a) <- nothing, flag -> Ref.write [ value ] cell
      | true -> Ref.modify_ identity cell

annotatedLast :: Boolean -> Effect Unit
annotatedLast flag =
  let cell = unsafePerformEffect (Ref.new [])
  in case unit of
    _
      | flag -> Ref.modify_ identity cell
      | (Just value :: forall a. Maybe a) <- nothing -> Ref.write [ value ] cell
      | true -> pure unit
