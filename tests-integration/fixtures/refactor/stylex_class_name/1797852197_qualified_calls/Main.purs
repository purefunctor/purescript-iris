module Main where

import Iris.StyleX as StyleX

styles = StyleX.create
  { button: { color: "red" }
  , active: { color: "blue" }
  }

button :: String
button = (StyleX.props styles.button).className

toggle :: Boolean -> String
toggle active = ( StyleX.props [ styles.button, StyleX.conditional active styles.active ] ).className

element :: Boolean -> { className :: String, title :: String }
element active =
  { className:
      (StyleX.props
        [ styles.button
        , StyleX.conditional active styles.active
        ])
        .className
  , title: "Button"
  }
