package
{
   import Game.System.GameObject.Character.ZBuildWall;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5314")]
   public dynamic class wall_mc extends ZBuildWall
   {
      
      public function wall_mc()
      {
         super();
         addFrameScript(24,this.frame25,29,this.frame30,54,this.frame55);
      }
      
      internal function frame25() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame30() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame55() : *
      {
         stop();
      }
   }
}

