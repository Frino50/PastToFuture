package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Golem extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Golem()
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
            if(this.currentFrame == 138)
            {
               if(setHitTest(this,this.boxHit,6,0.8,"stun",1.2,3,0.6))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.strikeEffect(clip.x - 50,clip.y - 40,2,-1);
                  }
                  else
                  {
                     mGF.effectMgr.strikeEffect(clip.x + 50,clip.y - 40,2,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_strike4",0.7);
               }
               mGF.soundMgr.playSoundEffect("hit_ground5",1);
            }
            if(this.currentFrame == 150)
            {
               if(setHitTest(this,this.boxHit,6,0.7,"stun",1.2,3,0.6))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.strikeEffect(clip.x - 90,clip.y - 45,2,-1);
                  }
                  else
                  {
                     mGF.effectMgr.strikeEffect(clip.x + 90,clip.y - 45,2,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_strike4",0.6);
               }
               mGF.soundMgr.playSoundEffect("hit_ground5",1);
            }
            if(this.currentFrame == 135)
            {
               mGF.soundMgr.playSoundEffect("se_swing3",0.5);
            }
            if(this.currentFrame == 147)
            {
               mGF.soundMgr.playSoundEffect("se_swing3",0.4);
            }
            if(this.currentFrame >= 42 && this.currentFrame <= 54)
            {
               setSpeed(1);
            }
            else if(this.currentFrame >= 63 && this.currentFrame <= 82)
            {
               setSpeed(1);
            }
            else if(this.currentFrame >= 92 && this.currentFrame <= 100)
            {
               setSpeed(1);
            }
            else
            {
               setSpeed(0);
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

