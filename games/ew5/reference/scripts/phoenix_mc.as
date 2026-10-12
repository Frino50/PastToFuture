package
{
   import Game.System.GameObject.Character.Phoenix;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2904")]
   public dynamic class phoenix_mc extends Phoenix
   {
      
      public function phoenix_mc()
      {
         super();
         addFrameScript(32,this.frame33,62,this.frame63,152,this.frame153,191,this.frame192);
      }
      
      internal function frame33() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame63() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame153() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame192() : *
      {
         stop();
      }
   }
}

