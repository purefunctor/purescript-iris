module Main where

import Prelude

import Effect (Effect)
import Effect.Uncurried (EffectFn1, runEffectFn1)
import Library as Library

foreign import record :: String -> Effect Unit

main :: Effect Unit
main = do
  record "start"
  name <- pure "Iris"
  record name

andThen :: forall f a b. Apply f => f a -> f b -> f b
andThen first second = first *> second

paired :: String -> Effect Unit
paired name =
  let start = record "start"
      finish = record name
  in andThen start finish

ignored :: String -> Effect Unit
ignored name =
  let action = record name
  in Library.ignore action

repeated :: String -> Effect Unit
repeated name =
  let action = record name
  in do
    Library.ignore action
    Library.ignore action

direct :: String -> Effect Unit
direct name = Library.ignoreResult (record name)

foreign import measure :: EffectFn1 String Int

uncurried :: String -> Effect Unit
uncurried name =
  Library.ignore
    (runEffectFn1 measure name)

bound :: String -> Effect Unit
bound name =
  let action = runEffectFn1 measure name
  in Library.ignore action

continued :: (String -> Effect String) -> String -> Effect Unit
continued emit name =
  let first = emit name
      suffix = name <> "!"
  in Library.step first \r -> Library.step (emit r) \s -> record (s <> suffix)

destructured :: Effect { name :: String, suffix :: String } -> Effect Unit
destructured action = Library.step action \row@{ name } -> record (name <> row.suffix)
