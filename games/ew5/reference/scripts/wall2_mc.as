package
{
   import Game.System.GameObject.Character.ZBuildWall;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5327")]
   public dynamic class wall2_mc extends ZBuildWall
   {
      
      public function wall2_mc()
      {
         super();
         addFrameScript(4,this.frame5,9,this.frame10,33,this.frame34);
      }
      
      internal function frame5() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame10() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame34() : *
      {
         stop();
      }
   }
}

