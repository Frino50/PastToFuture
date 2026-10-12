package
{
   import Game.System.GameObject.Character.Golem;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol895")]
   public dynamic class golem_mc extends Golem
   {
      
      public function golem_mc()
      {
         super();
         addFrameScript(40,this.frame41,99,this.frame100,174,this.frame175,194,this.frame195,205,this.frame206,215,this.frame216,234,this.frame235,284,this.frame285);
      }
      
      internal function frame41() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame100() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame175() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame195() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame206() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame216() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame235() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame285() : *
      {
         stop();
      }
   }
}

