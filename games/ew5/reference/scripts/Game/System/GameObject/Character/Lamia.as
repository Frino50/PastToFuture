package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Lamia extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Lamia()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 85)
            {
               if(setHitTest(this,this.boxHit,6,1,"stun",1.2,4,0.5))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.crushEffect(clip.x - 50,clip.y - 40,1.5,-1);
                  }
                  else
                  {
                     mGF.effectMgr.crushEffect(clip.x + 50,clip.y - 40,1.5,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_stab3",0.6);
               }
            }
            if(this.currentFrame == 82)
            {
               mGF.soundMgr.playSoundEffect("se_swing2",0.6);
            }
            if(this.currentFrame == 85)
            {
               mGF.soundMgr.playSoundEffect("hit_slash2",0.8);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

