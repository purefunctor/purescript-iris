module Main (run) where

import Prelude

import Effect (Effect)
import Iris.Effect (class Has, type (&))
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

type Report = String -> Effect Unit

newtype Name = Name String

newtype Count = Count Int

greeting :: forall error services. Has Name services => Eff error services String
greeting = do
  Name name <- Eff.service @Name
  pure ("hello " <> name)

say :: forall error services. Report -> String -> Eff error services Unit
say report message = Eff.liftEffect (report message)

program :: forall error services. Has (Name & Count) services => Report -> Eff error services Unit
program report = do
  say report "start"
  outer <- greeting
  inner <- Eff.provide { renamed: Name "inner" } greeting
  Count count <- Eff.service @Count
  combined <- (\left right -> left <> " & " <> right) <$> greeting <*> map show (pure count)
  say report (outer <> ", " <> inner <> ", " <> combined)

run :: Report -> Effect Unit
run report = do
  let
    action = void (Eff.launch { onUncaught: report } { name: Name "outer", count: Count 2 } (program report))
  report "built"
  action
  action
